//! Rapoo VT 系列鼠标：电量由接收器被动推送，不需要任何命令。
//!
//!   * 新固件：FF00:0002 上的 report 07，[7] = 状态、[8] = 电量%，[1] 低半字节是连接方式
//!   * 老固件：FF00:0002 上的 7 字节 BB B0，[5] = 状态、[6] = 电量%（充电时可能报 0x7F 未知）
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn state_of(pct: u8, charging: bool) -> BatteryState {
    if charging {
        BatteryState::Charging
    } else if pct >= 100 {
        BatteryState::Full
    } else {
        BatteryState::Discharging
    }
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 8, remain.min(600)) {
            // 新固件：report 07
            if let Some(d) = strip_rid(&resp, 0x07) {
                if d.len() >= 9 && d[8] <= 100 && d[8] > 0 {
                    return Ok(RawReading {
                        percent: d[8],
                        state: state_of(d[8], d[7] == 2),
                        voltage_mv: None,
                        source: format!("Rapoo VT · report 07（连接 {}）", d[0] & 0x0f),
                    });
                }
            }
            // 老固件：BB B0
            if resp.len() >= 7 && resp[0] == 0xbb && resp[1] == 0xb0 {
                let pct = resp[6];
                if pct <= 100 {
                    return Ok(RawReading {
                        percent: pct,
                        state: state_of(pct, resp[5] == 2),
                        voltage_mv: None,
                        source: "Rapoo VT · 老固件 BB B0".into(),
                    });
                }
            }
        }
    }
    Err("Rapoo 未收到推送帧（鼠标可能休眠，或本来就不会推送）".into())
}
