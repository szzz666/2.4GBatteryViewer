//! Endgame Gear 4K 无线鼠标（3367:1970 共享 4K 接收器）：
//! Feature 报告 0xA1（64 字节、无校验）在厂商集合 FF01:0002。
//!
//!   请求 [A1][cmd][target][载荷长度][00 …]，载荷从第 16 字节起
//!   回复 [A1][status]…：01 成功、03 忙（再读一次）、08 / 11 鼠标休眠或超出范围
//!   B4 = 读电量 → reply[16] = 电量%；这一族没有充电位
//! 失败时先发 0F（探测）让接收器恢复，再重发 B4。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

fn command(h: &hidapi::HidDevice, len: usize, cmd: u8, target: u8) -> Option<(u8, Vec<u8>)> {
    let mut req = vec![0u8; len];
    req[0] = 0xa1;
    req[1] = cmd;
    req[2] = target;
    h.send_feature_report(&req).ok()?;
    let mut buf = vec![0u8; len];
    for attempt in 0..3 {
        std::thread::sleep(std::time::Duration::from_millis(150 + attempt * 100));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0xa1;
        if h.get_feature_report(&mut buf).is_err() || buf.len() < 20 || buf[0] != 0xa1 {
            return None;
        }
        if buf[1] != 0x03 {
            return Some((buf[1], buf));
        }
    }
    Some((0x03, buf))
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(64);
    let mut res = command(&h, len, 0xb4, 0x00);
    if res.as_ref().map(|(s, _)| *s).unwrap_or(0) != 0x01 {
        let _ = command(&h, len, 0x0f, 0x0f);
        let _ = command(&h, len, 0x0f, 0x01);
        res = command(&h, len, 0xb4, 0x00);
    }
    let (status, buf) = res.ok_or_else(|| "Endgame Gear：接收器无回复".to_string())?;
    if status == 0x08 || status == 0x11 {
        return Err("Endgame Gear：鼠标休眠或超出范围".into());
    }
    if status != 0x01 {
        return Err(format!("Endgame Gear：接收器状态 {status:02X}"));
    }
    let pct = buf[16];
    if pct > 100 {
        return Err("Endgame Gear：电量越界".into());
    }
    Ok(RawReading {
        percent: pct,
        state: if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: "Endgame Gear · B4 电量".into(),
    })
}
