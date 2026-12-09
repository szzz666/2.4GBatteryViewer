//! Sprime PM1 / Ninjutso Sora 系：Feature Report 5 + 命令 0x15 状态查询。
//!
//!   SET_FEATURE [05 15 00 00 01 …]（32 字节），等 15 ms
//!   GET_FEATURE 5 → [05][15]…[9] 电量、[10] 充电、[11] 充满、[12] 在线
//! 下标都把 report id 算在内。接收器在、鼠标关机时 [12] 为 0。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let cable = matches!(iface.product_id, 0xac11 | 0xac12 | 0xac13);
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(32);
    let mut req = vec![0u8; len];
    req[0] = 0x05;
    req[1] = 0x15;
    req[4] = 0x01;
    let mut buf = vec![0u8; len];
    let mut answered = false;
    let mut result: Option<(u8, bool, bool, bool)> = None;
    for attempt in 0..4 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(90));
        }
        if h.send_feature_report(&req).is_err() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(15));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x05;
        if h.get_feature_report(&mut buf).is_err() || buf.len() < 13 || buf[0] != 0x05 || buf[1] != 0x15 {
            continue;
        }
        if buf[9] > 100 {
            continue;
        }
        answered = true;
        let full = buf[11] != 0;
        let online = cable || buf[12] != 0;
        let charging = online && buf[10] != 0 && !full;
        result = Some((buf[9], charging, full, online));
        if online {
            break;
        }
    }
    if !answered {
        return Err("Sprime / Ninjutso：状态查询无回复".into());
    }
    let (pct, charging, full, online) = result.ok_or_else(|| "Sprime / Ninjutso：无读数".to_string())?;
    if !online {
        return Err("Sprime / Ninjutso：接收器在，鼠标未连接".into());
    }
    Ok(RawReading {
        percent: if full { 100 } else { pct },
        state: if full {
            BatteryState::Full
        } else if charging {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: "Feature 05 + 15 · 状态查询".into(),
    })
}
