//! Turtle Beach Stealth 700 Gen 3（10F5 发射器 / 线缆）：Airoha RACE + CoAP JSON。
//!
//!   FF13:0001（interface 3）上的输出报告 06：06 <len16 LE> <RACE 字节>
//!   1. RACE 0x9942 激活芯片的 CoAP 客户端：05 5A 02 00 42 99
//!   2. RACE 0x9902 承载 CoAP GET /GSI：05 5A 0A 00 02 99 40 01 00 01 B3 47 53 49
//!   回复是切成多份的 JSON：{"OR":"GSI","KVP":{… "240":"<电量>", …}}
//! 没有充电位（Swarm II 里键 250 一直是 0）。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn frame(payload: &[u8], len: usize) -> Vec<u8> {
    let mut out = vec![0u8; len.max(6 + payload.len())];
    out[0] = 0x06;
    let n = payload.len() as u16;
    out[1] = (n & 0xff) as u8;
    out[2] = (n >> 8) as u8;
    out[3..3 + payload.len()].copy_from_slice(payload);
    out
}

fn percent_from_json(text: &str) -> Option<u8> {
    // 找 "240":"<数字>"（值也可能是数字类型）
    let idx = text.find("\"240\"")?;
    let rest = &text[idx + 5..];
    let start = rest.find(|c: char| c.is_ascii_digit())?;
    let digits: String = rest[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    let v: u32 = digits.parse().ok()?;
    (v <= 100).then_some(v as u8)
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(62);
    let enable = [0x05u8, 0x5a, 0x02, 0x00, 0x42, 0x99];
    h.write(&frame(&enable, len)).ok();
    std::thread::sleep(std::time::Duration::from_millis(40));
    let get = [0x05u8, 0x5a, 0x0a, 0x00, 0x02, 0x99, 0x40, 0x01, 0x00, 0x01, 0xb3, 0x47, 0x53, 0x49];
    h.write(&frame(&get, len)).map_err(|e| format!("写入失败: {e}"))?;

    let mut text = String::new();
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(900) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(400)) {
            if resp.first() == Some(&0x07) {
                let payload = &resp[3..];
                let part: String = payload.iter().take_while(|b| **b != 0).map(|b| *b as char).collect();
                text.push_str(&part);
            }
        }
        if let Some(pct) = percent_from_json(&text) {
            return Ok(RawReading {
                percent: pct,
                state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                voltage_mv: None,
                source: "Turtle Beach · RACE 9902 GSI".into(),
            });
        }
    }
    Err("Turtle Beach：GSI 查询无回复（耳机可能关机）".into())
}
