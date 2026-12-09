//! Press Play ICARUS V2 Nearlink（7768:6434）与 AJAZZ AJ159NL（7768:6425）：
//! FFB2:0001 上的 64 字节 report 06。
//!
//!   ICARUS：写出 [06 05 …]，回复 [06 05 26 …]，电量在第 13 字节
//!   AJAZZ ：接收器被动推 [06 FA …]，第 6 字节电量、第 7 字节充电位
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(64)];
    req[0] = 0x06;
    req[1] = 0x05;
    h.write(&req).ok();
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(700) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            let d = match strip_rid(&resp, 0x06) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 14 {
                continue;
            }
            if d[1] == 0x05 && d[2] == 0x26 {
                let pct = d[13];
                if pct <= 100 {
                    return Ok(RawReading {
                        percent: pct,
                        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                        voltage_mv: None,
                        source: "ICARUS V2 · 06 05 26".into(),
                    });
                }
            }
            if d[1] == 0xfa && d.len() >= 8 {
                let pct = d[6];
                if pct <= 100 {
                    return Ok(RawReading {
                        percent: pct,
                        state: if d[7] != 0 {
                            BatteryState::Charging
                        } else if pct >= 100 {
                            BatteryState::Full
                        } else {
                            BatteryState::Discharging
                        },
                        voltage_mv: None,
                        source: "AJAZZ NearLink · 06 FA".into(),
                    });
                }
            }
        }
    }
    Err("Press Play / AJAZZ NearLink 无有效回复".into())
}
