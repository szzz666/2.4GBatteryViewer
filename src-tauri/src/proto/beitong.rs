//! BEITONG（北通）KP20 / KP40D 手柄：00FF:0003 厂商集合，64 字节报告、report id 02。
//!
//! report id 之后的每个字节都在两个方向上被同一个半字节置换打乱：
//!   enc(x) = S[x >> 4] << 4 | ((x & 0x0F) ^ 0x08)，S = 0 A 6 F 1 C 2 9 E 3 7 D 4 B 5 8
//!   载荷之后的补零按明文 0 发送。
//!   请求（明文）02 15 → 线上 02 AD 00 …
//!   回复（明文）02 15 <电量 0..100> 00 <充电状态>
//! 接收器不需要 iControl 的配置模式，直接应答。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

const S: [u8; 16] = [0x0, 0xa, 0x6, 0xf, 0x1, 0xc, 0x2, 0x9, 0xe, 0x3, 0x7, 0xd, 0x4, 0xb, 0x5, 0x8];

fn enc(x: u8) -> u8 {
    S[(x >> 4) as usize] << 4 | ((x & 0x0f) ^ 0x08)
}

fn dec(x: u8) -> u8 {
    let h = S.iter().position(|v| *v == x >> 4).unwrap_or(0) as u8;
    h << 4 | ((x & 0x0f) ^ 0x08)
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(64)];
    req[0] = 0x02;
    req[1] = enc(0x15);
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x02) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 5 {
                continue;
            }
            let cmd = dec(d[1]);
            if cmd != 0x15 {
                continue;
            }
            let pct = dec(d[2]);
            let state = dec(d[4]);
            if pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if state & 0x0f != 0 || state != 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "BEITONG · 02 15".into(),
            });
        }
    }
    Err("BEITONG 手柄无有效回复（可能不在 XInput 模式）".into())
}
