//! Flydigi 飞智 Vader 5 Pro（37D7:2401，无编号报告）与 Apex 5（37D7:2501，报告 03）：
//! FFA0:0001 上的 SDL 兼容查询。
//!
//!   写 [rid, 5A, A5, 07, 00, 00] → 回复以 5A A5 07 开头（判断固件的新旧）
//!   写 [rid, 5A, A5, 01, 02, 00] → 回复 [5] = 型号 id、[6] = 连接方式、[11] 高 4 位 = 状态、
//!        低 4 位 = 电量档位（0..5）
//!   电量 = 状态 2 时 100，否则 档位 × 20；状态 1 = 充电
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn reply(h: &hidapi::HidDevice, cmd: u8, timeout_ms: i32) -> Option<Vec<u8>> {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(400) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 1, remain.min(300)) {
            let d = if resp.len() >= 4 && resp[0] == 0x04 && resp[1] == 0x5a && resp[2] == 0xa5 {
                &resp[1..]
            } else {
                &resp[..]
            };
            if d.len() >= 5 && d[0] == 0x5a && d[1] == 0xa5 && d[2] == cmd {
                return Some(d.to_vec());
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let rid: u8 = match iface.product_id {
        0x2401 => 0x00,
        0x2501 => 0x03,
        _ => 0x00,
    };
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(6);

    let mut req = vec![0u8; len];
    req[0] = rid;
    req[1] = 0x5a;
    req[2] = 0xa5;
    req[3] = 0x07;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let modern = reply(&h, 0x07, timeout_ms).map(|r| r.get(3) == Some(&1)).unwrap_or(false);

    drain(&h, 2);
    let mut req = vec![0u8; len];
    req[0] = rid;
    req[1] = 0x5a;
    req[2] = 0xa5;
    req[3] = 0x01;
    req[4] = 0x02;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let r = reply(&h, 0x01, timeout_ms).ok_or_else(|| "Flydigi：信息查询无回复".to_string())?;
    if r.len() < 12 {
        return Err("Flydigi：回复长度不足".into());
    }
    let level = r[11] & 0x0f;
    let state = r[11] >> 4;
    if state > 2 || level > 5 {
        return Err("Flydigi：状态字节无效".into());
    }
    let connection = r[6];
    if modern {
        if connection > 1 {
            return Err("Flydigi：连接方式字节无效".into());
        }
    } else if connection != 1 && connection != 2 {
        return Err("Flydigi：连接方式字节无效".into());
    }
    let pct = if state == 2 { 100 } else { level * 20 };
    Ok(RawReading {
        percent: pct,
        state: if state == 1 {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: format!("Flydigi · 5A A5 01（型号 {}）", r[5]),
    })
}
