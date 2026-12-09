//! Cooler Master 无线鼠标（VID 2516，接收器 01B7 / 线缆 0167、0169）：
//! 厂商接口 3、usage FF0A、无报告 id，接收器 32 字节、线缆 64 字节。
//!
//!   请求 [46 81 00]
//!   状态 [47 81 型号] … [10] 电量、[11] 充电（0 = 否）、[12] 链路（0 线缆 / 1 接收器）
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(3)];
    req[0] = 0x46;
    req[1] = 0x81;
    req[2] = 0x00;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            if resp.len() < 13 || resp[0] != 0x47 || resp[1] != 0x81 {
                continue;
            }
            let pct = resp[10];
            if pct > 100 {
                continue;
            }
            let charging = resp[11] != 0;
            let link = resp[12];
            return Ok(RawReading {
                percent: pct,
                state: if charging || link == 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("Cooler Master · 47 81 型号 {}（链路 {link}）", resp[2]),
            });
        }
    }
    Err("Cooler Master 状态报告无回复".into())
}
