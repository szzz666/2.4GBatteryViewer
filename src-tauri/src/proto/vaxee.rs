//! VAXEE 4K / 8K 接收器与 ZYGEN NP-01S V2 线缆（3057）：Feature 0x0E 只读命令。
//!
//!   请求 [0E A5 <cmd> 01 01 …]（64 字节）
//!   回复 [0E A5 <cmd> … 01 <值> …]，[4] == 1 表示成功，值在 [5]
//!   0B = 电量%、10 = 是否充电（1 = 是）
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

fn query(h: &hidapi::HidDevice, len: usize, cmd: u8) -> Option<u8> {
    let mut req = vec![0u8; len];
    req[0] = 0x0e;
    req[1] = 0xa5;
    req[2] = cmd;
    req[3] = 0x01; // READ（不是 02 WRITE）
    req[4] = 0x01;
    h.send_feature_report(&req).ok()?;
    std::thread::sleep(std::time::Duration::from_millis(100));
    let mut buf = vec![0u8; len];
    buf[0] = 0x0e;
    let n = h.get_feature_report(&mut buf).ok()?;
    if n < 6 || buf[0] != 0x0e || buf[1] != 0xa5 || buf[2] != cmd || buf[4] != 1 {
        return None;
    }
    Some(buf[5])
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(64);
    let pct = query(&h, len, 0x0b).ok_or_else(|| "VAXEE：读电量命令无回复".to_string())?;
    if pct > 100 {
        return Err("VAXEE：电量越界".into());
    }
    let charging = query(&h, len, 0x10).unwrap_or(0) == 1;
    Ok(RawReading {
        percent: pct,
        state: if charging {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: "VAXEE · 0E A5".into(),
    })
}
