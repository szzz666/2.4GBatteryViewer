//! MSI 2.4G 接收器：查询式（0F 20）与被动式（GM41 的 A0 … 07 …）。
//!
//! 查询：写出 00 0F 20，回 0F 20 … [14]：bit7 充电、bit0..6 电量
//! GM41：只在鼠标移动时推 A0 <raw> 07 <flags> 94 00 94，raw 随放电下降
//!       百分比 ≈ (raw × 51 + 1760 + 50) / 100（线性拟合自上游实测）
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn query(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; iface.output_len.max(3) as usize];
    req[0] = 0x00;
    req[1] = 0x0f;
    req[2] = 0x20;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    for resp in read_reports(&h, 8, timeout_ms.max(500)) {
        let d = match strip_rid(&resp, 0x0f) {
            Some(d) => d,
            None => continue,
        };
        if d.len() < 15 || d[1] != 0x20 {
            continue;
        }
        let raw = d[14];
        let level = raw & 0x7f;
        if level > 100 {
            continue;
        }
        let charging = raw & 0x80 != 0;
        if level == 0 && !charging {
            return Err("MSI：鼠标休眠（电量读到 0，保留上次读数）".into());
        }
        return Ok(RawReading {
            percent: level,
            state: if charging {
                BatteryState::Charging
            } else if level >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: None,
            source: "MSI Center · 0F 20".into(),
        });
    }
    Err("MSI 协议无有效回复".into())
}

fn passive(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    for resp in read_reports(&h, 12, timeout_ms.max(1200)) {
        let d = match strip_rid(&resp, 0xa0) {
            Some(d) => d,
            None => continue,
        };
        if d.len() < 7 || d[2] != 0x07 {
            continue;
        }
        let raw = d[1] as i32;
        let pct = ((raw * 51 + 1760 + 50) / 100).clamp(0, 100) as u8;
        return Ok(RawReading {
            percent: pct,
            state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
            voltage_mv: None,
            source: format!("MSI GM41 被动帧 · raw 0x{raw:02X}（估算）"),
        });
    }
    Err("MSI GM41 未收到移动时的被动帧（鼠标睡着或没在动）".into())
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    if iface.usage_page == 0xff10 {
        passive(api, iface, timeout_ms)
    } else {
        query(api, iface, timeout_ms)
    }
}
