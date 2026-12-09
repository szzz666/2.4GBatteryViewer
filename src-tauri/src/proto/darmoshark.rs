//! Darmoshark M3 / M3S 的 Telink 接收器（248A:FF30 / FF31）：
//! 008C:0001 上的 Feature 0x51（33 字节报告、特征长度 1001）。
//!
//!   0x51 + 0x03（bond）：回 [51 03][vid lo hi][pid lo hi]…，[7] 必须非零
//!   0x51 + 0x06（identify）：回 [51 06][..][.. = 1][vid][pid][..][11] = 电量%
//! bond 会先清掉接收器 Feature 缓冲里上一次的电量回复。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

const FEATURE: u8 = 0x51;

fn query(h: &hidapi::HidDevice, len: usize, op: u8) -> Option<Vec<u8>> {
    let mut req = vec![0u8; len];
    req[0] = FEATURE;
    req[1] = op;
    h.send_feature_report(&req).ok()?;
    let mut buf = vec![0u8; len];
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
    while std::time::Instant::now() < deadline {
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = FEATURE;
        if let Ok(n) = h.get_feature_report(&mut buf) {
            if n >= 12 && buf[0] == FEATURE && buf[1] == op {
                return Some(buf);
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let mouse: u16 = match iface.product_id {
        0xff30 => 0xff12,
        0xff31 => 0xff18,
        _ => return Err("Darmoshark：不是已知的接收器 id".into()),
    };
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).min(65).max(33);
    let bond = query(&h, len, 0x03).ok_or_else(|| "Darmoshark：bond 查询无回复".to_string())?;
    if u16::from_le_bytes([bond[3], bond[4]]) != 0x248a
        || u16::from_le_bytes([bond[5], bond[6]]) != mouse
        || bond[7] == 0
    {
        return Err("Darmoshark：接收器在，但配对信息不匹配".into());
    }
    let id = query(&h, len, 0x06).ok_or_else(|| "Darmoshark：identify 查询无回复".to_string())?;
    if id[2] != 1 || id[11] > 100 {
        return Err("Darmoshark：identify 回复无效".into());
    }
    let pct = id[11];
    Ok(RawReading {
        percent: pct,
        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: None,
        source: "Darmoshark · 51 03/06".into(),
    })
}
