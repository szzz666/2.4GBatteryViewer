//! Zebronics 等 Compx 系鼠标（接收器 3554:FC0A）：FF02:0002 上的 7 字节 Feature 报告 06，只读。
//!
//!   回复 [06][00][02][00][滚动计数][电量][…] —— 电量在第 5 字节，没有充电位
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(8);
    let mut buf = vec![0u8; len];
    for _ in 0..3 {
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x06;
        if h.get_feature_report(&mut buf).is_err() {
            std::thread::sleep(std::time::Duration::from_millis(30));
            continue;
        }
        if buf.len() < 8 || buf[0] != 0x06 || buf[1] != 0x00 || buf[2] != 0x02 {
            continue;
        }
        let pct = buf[5];
        if pct > 100 {
            continue;
        }
        return Ok(RawReading {
            percent: pct,
            state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
            voltage_mv: None,
            source: "Compx Zebronics · Feature 06".into(),
        });
    }
    Err("Zebronics 特征报告无有效回复".into())
}
