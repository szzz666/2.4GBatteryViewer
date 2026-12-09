//! Rongyuan 2.4G 接收器（Attack Shark / AJAZZ / 部分 MSI，VID 3151 等）：
//! FFFF:0002 上的 Feature 报告 0，一次返回键盘与鼠标两个槽位。
//!
//!   请求 [00 F7 00 …]
//!   回复 [00][ok][键盘电量][鼠标电量][键盘离线][鼠标离线]…
//! 状态帧里没有型号名，名称仍用接收器的产品串。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(8);
    let mut req = vec![0u8; len];
    req[0] = 0x00;
    req[1] = 0xf7;
    h.send_feature_report(&req)
        .map_err(|e| format!("Rongyuan 发送失败: {e}"))?;
    std::thread::sleep(std::time::Duration::from_millis(30));

    let mut buf = vec![0u8; len];
    for _ in 0..3 {
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x00;
        if h.get_feature_report(&mut buf).is_err() {
            std::thread::sleep(std::time::Duration::from_millis(30));
            continue;
        }
        if buf.len() < 6 || buf[1] == 0 {
            continue;
        }
        let kb_pct = buf[2];
        let ms_pct = buf[3];
        let kb_off = buf[4] != 0;
        let ms_off = buf[5] != 0;
        let (pct, kind) = if !ms_off && ms_pct > 0 && ms_pct <= 100 {
            (ms_pct, "鼠标")
        } else if !kb_off && kb_pct > 0 && kb_pct <= 100 {
            (kb_pct, "键盘")
        } else {
            return Err("Rongyuan：两个槽位都离线（设备可能关机）".into());
        };
        return Ok(RawReading {
            percent: pct,
            state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
            voltage_mv: None,
            source: format!("Rongyuan · F7 状态（{kind}槽位）"),
        });
    }
    Err("Rongyuan 状态查询无回复".into())
}
