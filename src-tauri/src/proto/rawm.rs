//! RAWM / SADES（1915 系 Nordic 接收器，RAWM HUB 协议）：
//! FF00:0001 上的 64 字节无编号输入 / 输出报告。
//!
//!   包 [0]=类型|长度：0x80 = 事件数据、0xC0|n = ESB 通道 n（接收器后面的鼠标是通道 0）
//!   事件流以 FF FF FF FF 开头，随后 [cmd | ((len>>4)&0xF0), len & 0xFF, 正文…]
//!   只用 HUB 连接时发的 CMD_QUERY(0x01) 与 CMD_PING(0x0E)：
//!     CMD_QUERY_RESULT(0x02) 带 JSON，鼠标里有 "battery"（电量）与 "chr"（1 = 充电）
//! 设备只在主机持续发包时才应答，所以发完查询后再 ping 几次。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn packet(event: &[u8], channel: Option<u8>) -> Vec<u8> {
    let mut p = vec![0x00u8];
    if let Some(c) = channel {
        p.push(0xc0 | (c & 0x3f));
    }
    p.push(0x80 | (event.len() as u8 & 0x3f));
    p.extend_from_slice(event);
    p
}

fn query_event() -> Vec<u8> {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut e = vec![0x01u8, 0, 0x03, 0x00, 0x00];
    for i in 0..8 {
        e.push(((secs >> (8 * i)) & 0xff) as u8);
    }
    e[1] = e.len() as u8;
    e
}

fn ping_event() -> Vec<u8> {
    vec![0x0e, 0x04, 0x00, 0x00]
}

fn json_number(text: &str, key: &str) -> Option<i64> {
    let pat = format!("\"{key}\"");
    let idx = text.find(&pat)?;
    let rest = &text[idx + pat.len()..];
    let start = rest.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let digits: String = rest[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    digits.parse().ok()
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let send = |ev: &[u8]| {
        let _ = h.write(&packet(ev, Some(0)));
    };
    send(&query_event());

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1200) as u64);
    let mut text = String::new();
    let mut last_ping = std::time::Instant::now();
    while std::time::Instant::now() < deadline {
        for resp in read_reports(&h, 4, 150) {
            // 事件流里只留可打印的 JSON 片段
            for b in resp.iter() {
                let c = *b as char;
                if c.is_ascii_graphic() || c == ' ' {
                    text.push(c);
                }
            }
        }
        if let (Some(pct), chr) = (json_number(&text, "battery"), json_number(&text, "chr")) {
            if (0..=100).contains(&pct) {
                return Ok(RawReading {
                    percent: pct as u8,
                    state: if chr.unwrap_or(0) == 1 {
                        BatteryState::Charging
                    } else if pct >= 100 {
                        BatteryState::Full
                    } else {
                        BatteryState::Discharging
                    },
                    voltage_mv: None,
                    source: "RAWM HUB · QUERY_RESULT".into(),
                });
            }
        }
        if last_ping.elapsed() > std::time::Duration::from_millis(120) {
            send(&ping_event());
            last_ping = std::time::Instant::now();
        }
    }
    Err("RAWM：没有收到 QUERY_RESULT（鼠标可能休眠）".into())
}
