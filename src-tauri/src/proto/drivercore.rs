//! DriverCore 协议（Arbiter Studio / WLmouse 等共用）：
//! FFFF:0000 上的 65 字节 Feature Report 0。
//!
//!   SET_FEATURE [00 00 00 02 02 00 83 00 …]，等 ~100 ms
//!   GET_FEATURE 0 → [00][status][..][..][02][..][83][充电][电量%]
//!   status A1 / A2 = 已应答，A0 = 鼠标休眠
//! 有的固件不带开头的 report id，所以这里按 0x83 标记定位再取两个字节。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

fn parse(buf: &[u8]) -> Option<(u8, bool, u8)> {
    let base = if buf[0] == 0x00 { 1 } else { 0 };
    if buf.len() < base + 9 {
        return None;
    }
    if buf[base + 4] != 0x02 || buf[base + 6] != 0x83 {
        return None;
    }
    let status = buf[base];
    let charging = buf[base + 7] == 1;
    let pct = buf[base + 8];
    if pct > 100 {
        return None;
    }
    Some((pct, charging, status))
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(65);
    let mut req = vec![0u8; len];
    req[3] = 0x02;
    req[4] = 0x02;
    req[6] = 0x83;
    h.send_feature_report(&req)
        .map_err(|e| format!("DriverCore 发送失败: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(100));

    let mut buf = vec![0u8; len];
    for _ in 0..3 {
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x00;
        if h.get_feature_report(&mut buf).is_err() {
            std::thread::sleep(std::time::Duration::from_millis(40));
            continue;
        }
        if let Some((pct, charging, status)) = parse(&buf) {
            if status == 0xa0 {
                return Err("DriverCore：鼠标休眠（status A0）".into());
            }
            if pct == 0 && !charging {
                return Err("DriverCore：电量为 0，鼠标关机或未配对".into());
            }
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
                source: format!("DriverCore · status {status:02X}"),
            });
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    Err("DriverCore 协议无有效回复".into())
}
