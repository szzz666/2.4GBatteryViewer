//! 8BitDo 无线手柄 / 键盘（VID 2DC8）。
//!
//! 1. D-input 蓝牙模式：手柄自己的输入报告（usage 0001:0005，≥15 / 34 字节，报告 01 或 04），
//!    第 14 字节 bits0..6 = 电量、bit7 = 充电 —— 被动读取即可。
//! 2. X-input 模式的接收器（2DC8:310B 等）在 FF7A / FFA0 上应答只读状态查询：
//!      [81 04 21 01 00 00 06 …] → [02 04 04 00 21 01 06 00 …]，第 18 字节 = 电量
//!      [81 04 20 01 …]          → 第 18 字节 = 1 表示手柄已连上
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn dinput(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1000) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            if resp.len() < 15 || resp[0] != 0x01 && resp[0] != 0x04 {
                continue;
            }
            let v = resp[14];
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
                source: format!("8BitDo · D-input 报告 {:02X}", resp[0]),
            });
        }
    }
    Err("8BitDo D-input：没有收到带电量字节的报告".into())
}

fn vendor(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.output_len as usize).max(64);
    let query = |bytes: &[u8]| {
        let mut req = vec![0u8; len];
        req[..bytes.len()].copy_from_slice(bytes);
        drain(&h, 2);
        h.write(&req).ok()
    };
    // 先查链路
    if query(&[0x81, 0x04, 0x20, 0x01]).is_some() {
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
        while std::time::Instant::now() < deadline {
            for resp in read_reports(&h, 2, 150) {
                if let Some(d) = strip_rid(&resp, 0x02) {
                    if d.len() > 18 && d[18] != 1 {
                        return Err("8BitDo：接收器在，但手柄未连接".into());
                    }
                }
            }
        }
    }
    query(&[0x81, 0x04, 0x21, 0x01, 0x00, 0x00, 0x06])
        .ok_or_else(|| "8BitDo：电量查询发送失败".to_string())?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x02) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 19 || d[4] != 0x21 {
                continue;
            }
            let pct = d[18];
            if pct == 0 || pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                voltage_mv: None,
                source: "8BitDo · 81 04 21 01".into(),
            });
        }
    }
    Err("8BitDo 厂商通道无有效回复".into())
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    if iface.usage_page == 0x0001 && iface.usage == 0x0005 {
        dinput(api, iface, timeout_ms)
    } else {
        vendor(api, iface, timeout_ms)
    }
}
