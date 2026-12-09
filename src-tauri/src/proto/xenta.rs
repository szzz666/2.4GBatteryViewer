//! Xenta 系 2.4G 接收器（Inphic / Delux / Motospeed / Attack Shark / IO Nova 等）的被动帧。
//!
//! 帧格式（usage 000A 的状态集合）：03 <型号> <40|41> <状态> <电量> …
//! 接收器只在设备有动作时推送，所以连续两帧电量一致才采信（上游 Inphic 的做法）。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 8);
    let mut last: Option<u8> = None;
    for resp in read_reports(&h, 24, timeout_ms.max(900)) {
        let d = match strip_rid(&resp, 0x03) {
            Some(d) => d,
            None => continue,
        };
        if d.len() < 5 || (d[2] != 0x40 && d[2] != 0x41) {
            continue;
        }
        let level = d[4];
        if level > 100 {
            continue;
        }
        if last == Some(level) {
            return Ok(RawReading {
                percent: level,
                state: if d[2] == 0x41 {
                    BatteryState::Charging
                } else if level >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("Xenta · 型号 {} · 帧 0x{:02X}", d[1], d[2]),
            });
        }
        last = Some(level);
    }
    match last {
        // 只看到一帧：设备可能停下来了，直接用它（比 0 帧强）
        Some(level) => Ok(RawReading {
            percent: level,
            state: if level >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: None,
            source: "Xenta · 单帧".into(),
        }),
        None => Err("未收到 Xenta 状态帧（设备可能处于休眠）".into()),
    }
}
