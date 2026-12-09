//! Switch Pro 兼容手柄（057E:2009，含 GameSir Tarantula Pro 的 Switch 模式）。
//!
//! SDL 文档：完整输入报告 0x30 的第 2 字节，bits7..5 = 电量档位（0..4）、bit4 = 充电。
//! 需要上位机先打开完整报告（Steam Input 等），这里只被动听，不主动改模式。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1000) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            if resp.len() < 3 || resp[0] != 0x30 {
                continue;
            }
            let level = (resp[2] >> 5) & 0x07;
            if level > 4 {
                continue;
            }
            let charging = (resp[2] & 0x10) != 0;
            let pct = level * 25;
            return Ok(RawReading {
                percent: pct,
                state: if charging {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("Switch Pro · 报告 0x30（档位 {level}/4）"),
            });
        }
    }
    Err("Switch Pro：没有收到 0x30 完整报告（需要先打开完整报告模式）".into())
}
