//! Valve Steam Controller（VID 28DE）：电量就在输入报告里。
//!
//!   老接收器（1142）：报告 01 00 04 0B …，第 14 字节 = 电量
//!   新报告（1302/1303/1304/1305）：报告 0x43，[1] = 2 表示充电、[2] = 电量
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let legacy = iface.product_id == 0x1142;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1200) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            if resp.len() < 15 {
                continue;
            }
            if legacy {
                if resp[0] != 0x01 || resp[1] != 0x00 || resp[2] != 0x04 || resp[3] != 11 || resp[14] > 100 {
                    continue;
                }
                let pct = resp[14];
                return Ok(RawReading {
                    percent: pct,
                    state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                    voltage_mv: None,
                    source: "Steam Controller · 老报告 0x01".into(),
                });
            }
            if resp[0] != 0x43 || resp[2] > 100 {
                continue;
            }
            let pct = resp[2];
            let charging = resp[1] == 2;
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
                source: "Steam Controller · 报告 0x43".into(),
            });
        }
    }
    Err("Steam Controller 没有收到带电量字节的报告".into())
}
