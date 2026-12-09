//! JBL Quantum 无线耳机，两套协议：
//!
//! HIDV1（350/360/610/810/910）：Feature 报告 id 0x68 = 无线链路（必须是 1），
//!   0x49 = 电量%，各返回一个字节（2 字节特征报告：[id][值]）。
//! HIDV3（520/650/850/950 及 X 系）：FF12 集合，feature 0x88 发 [88 00 DD 01 00 01 00 02 00 <feat lo> <feat hi>]，
//!   回复 input 0x86：[86 00 DD 01 00 01 …][10] 的高位 = 错误状态、[11..12] 回显 feature id、
//!   [13..14] 值长度、[15] 才是值：bit7 充电、bit0..6 电量。电量 feature = 0x000D。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn feature_byte(h: &hidapi::HidDevice, rid: u8) -> Option<u8> {
    let mut buf = [rid, 0xff];
    let n = h.get_feature_report(&mut buf).ok()?;
    if n < 2 || buf[0] != rid {
        return None;
    }
    Some(buf[1])
}

fn hidv1(api: &HidApi, iface: &HidInterface) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let linked = feature_byte(&h, 0x68).ok_or_else(|| "JBL HIDV1：GET 68 无回复".to_string())?;
    if linked != 1 {
        return Err("JBL：接收器在，但耳机没有连上".into());
    }
    let pct = feature_byte(&h, 0x49).ok_or_else(|| "JBL HIDV1：GET 49 无回复".to_string())?;
    if pct > 100 {
        return Err("JBL HIDV1：电量越界".into());
    }
    Ok(RawReading {
        percent: pct,
        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: None,
        source: "JBL HIDV1 · GET 49 / 68".into(),
    })
}

fn hidv3(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 2);
    let mut req = vec![0u8; (iface.output_len as usize).max(11)];
    req[0] = 0x88;
    req[1] = 0x00;
    req[2] = 0xdd;
    req[3] = 0x01;
    req[4] = 0x00;
    req[5] = 0x01;
    req[6] = 0x00;
    req[7] = 0x02;
    req[8] = 0x00;
    req[9] = 0x0d;
    req[10] = 0x00;
    h.send_feature_report(&req)
        .map_err(|e| format!("JBL HIDV3 feature 发送失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(700) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for r in read_reports(&h, 4, remain.min(400)) {
            if r.len() < 16 || r[0] != 0x86 || r[1] != 0x00 || r[2] != 0xdd || r[3] != 0x01 || r[4] != 0x00 || r[5] != 0x01 {
                continue;
            }
            if r[10] & 0x80 != 0 || r[11] != 0x0d || r[12] != 0x00 {
                continue;
            }
            if r[13] == 0 && r[14] == 0 {
                continue;
            }
            let v = r[15];
            let pct = v & 0x7f;
            if pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if v & 0x80 != 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "JBL HIDV3 · feature 000D".into(),
            });
        }
    }
    Err("JBL HIDV3 无有效回复（耳机可能关机）".into())
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    if iface.usage_page == 0xff12 {
        hidv3(api, iface, timeout_ms)
    } else {
        hidv1(api, iface)
    }
}
