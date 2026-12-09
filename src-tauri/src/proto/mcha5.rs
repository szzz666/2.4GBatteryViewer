//! MCHOSE A5 一代（VID 2023）：FFFF 页上的 Feature 报告 0，只读电量命令 0x83。
//!
//!   请求 [00][00 00][02 路线=鼠标][02 长度][00 页][83 命令]…
//!   回复 [00][A1 成功]…[00 页][83 命令][充电][电量]
//! 鼠标醒着才应答：写一次、等 34 ms，再回读最多 8 次（中间重发一次）。
//! 0xA3 = 不支持。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

fn build(len: usize) -> Vec<u8> {
    let mut req = vec![0u8; len];
    req[3] = 0x02;
    req[4] = 0x02;
    req[5] = 0x00;
    req[6] = 0x83;
    req
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(65);
    let req = build(len);
    let mut buf = vec![0u8; len];
    for attempt in 0..8 {
        if attempt == 0 || attempt == 4 {
            if h.send_feature_report(&req).is_err() {
                return Err("MCHOSE A5：Feature 发送失败".into());
            }
            std::thread::sleep(std::time::Duration::from_millis(34));
        }
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x00;
        if h.get_feature_report(&mut buf).is_err() {
            continue;
        }
        if buf[1] == 0xa3 {
            return Err("MCHOSE A5：该固件不支持 0x83 命令".into());
        }
        if buf[1] != 0xa1 {
            continue;
        }
        // 找到回显的命令字节 0x83，它前面是页号
        if let Some(idx) = buf.iter().take(12).position(|b| *b == 0x83) {
            if idx >= 1 && buf[idx - 1] == 0x00 && idx + 2 < buf.len() {
                let charging = buf[idx + 1] != 0;
                let pct = buf[idx + 2];
                if pct <= 100 {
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
                        source: "MCHOSE A5 · Feature 0 / 83".into(),
                    });
                }
            }
        }
    }
    Err("MCHOSE A5：鼠标休眠或未应答".into())
}
