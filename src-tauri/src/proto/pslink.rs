//! PlayStation Link 适配器（054C:0ECC）上的 PULSE Explore 耳塞：
//! FF01:0020（interface 3）上的 64 字节 Feature 报告，只读。
//!
//!   82：链路状态，字节 1 == 01 表示已连接
//!   A0：已连接设备的名称（ASCII 从字节 1 起）
//!   B0：设备状态，字节 55 = 两颗耳塞的档位（低 4 位左、高 4 位右，0..15 → 百分比）
//! 只对名字以 "PULSE Explore" 开头的设备解码（PULSE Elite 的布局未经验证）。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

fn nibble_to_percent(n: u8) -> u8 {
    ((n as u32 * 100 + 7) / 15) as u8
}

fn feature(h: &hidapi::HidDevice, rid: u8, len: usize) -> Option<Vec<u8>> {
    let mut buf = vec![0u8; len.max(64)];
    buf[0] = rid;
    let n = h.get_feature_report(&mut buf).ok()?;
    if n < 2 || buf[0] != rid {
        return None;
    }
    Some(buf[..n].to_vec())
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(64);
    let link = feature(&h, 0x82, len).ok_or_else(|| "PS Link：链路状态查询无回复".to_string())?;
    if link.get(1) != Some(&0x01) {
        return Err("PS Link：适配器在，但耳塞没有连接".into());
    }
    let name = feature(&h, 0xa0, len).map(|r| {
        r[1..]
            .iter()
            .take_while(|b| (0x20u8..0x7fu8).contains(b))
            .map(|b| *b as char)
            .collect::<String>()
    });
    let name = name.unwrap_or_default();
    if !name.starts_with("PULSE Explore") {
        return Err(format!("PS Link：设备「{name}」的布局未验证，暂不解码"));
    }
    let status = feature(&h, 0xb0, len).ok_or_else(|| "PS Link：设备状态无回复".to_string())?;
    let b = *status.get(55).ok_or_else(|| "PS Link：状态字节缺失".to_string())?;
    let left = nibble_to_percent(b & 0x0f);
    let right = nibble_to_percent(b >> 4);
    let pct = left.min(right);
    Ok(RawReading {
        percent: pct,
        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: None,
        source: format!("PS Link · PULSE Explore（左 {left}% / 右 {right}%）"),
    })
}
