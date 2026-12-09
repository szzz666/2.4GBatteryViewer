//! GameSir 无线手柄（XInput 模式下从厂商集合读电量）。
//!
//! A. Nova Lite / Nova 2 / Nova 2 Lite（接收器 3537:1098）：FF7A 上的 64 字节无编号报告
//!      请求 01 01 → 回复 [18] = 电量%；0xFF 表示在充电线上（不给百分比）
//!      Nova Vision / T3XS 同一条查询，但 [18] 的 bit7 = 充电、低 7 位 = 电量
//! B. Cyclone 3 / N3S：FF7A 上的 BaseInfo 查询 00 20 00 04 24
//!      回复 20 00 23 <31 字节载荷> <校验>：载荷[21] 电量、[22] = 1 表示在 USB / 底座上
//! C. Cyclone 2（FFF0:0040，输出 id 0F、输入 id 12）：写 0F 03 → 回复 [35] 充电、[36] 电量
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn ff7a(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.output_len as usize).max(64);

    // A：01 01 设备信息
    drain(&h, 2);
    let mut req = vec![0u8; len];
    req[0] = 0x01;
    req[1] = 0x01;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x01) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 19 || d[0] != 0x01 {
                continue;
            }
            let raw = d[18];
            if raw == 0xff {
                return Err("GameSir：在充电线上，固件不提供百分比".into());
            }
            let (pct, charging) = if raw > 100 {
                (raw & 0x7f, raw & 0x80 != 0)
            } else {
                (raw, false)
            };
            if pct > 100 {
                continue;
            }
            return Ok(mk(pct, charging, "FF7A · 01 01"));
        }
    }

    // B：BaseInfo
    drain(&h, 2);
    let mut req = vec![0u8; len];
    req[0] = 0x00;
    req[1] = 0x20;
    req[2] = 0x00;
    req[3] = 0x04;
    req[4] = 0x24;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x20) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 23 || d[0] != 0x20 || d[1] != 0x00 || d[2] != 0x23 {
                continue;
            }
            let pct = d[21];
            if pct > 100 {
                continue;
            }
            return Ok(mk(pct, d[22] == 1, "FF7A · BaseInfo"));
        }
    }
    Err("GameSir FF7A 无有效回复".into())
}

fn cyclone2(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 2);
    let mut req = vec![0u8; (iface.output_len as usize).max(2)];
    req[0] = 0x0f;
    req[1] = 0x03;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x12) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 37 {
                continue;
            }
            let charging = d[35] != 0;
            let pct = d[36];
            if pct > 100 {
                continue;
            }
            return Ok(mk(pct, charging, "FFF0 · 0F 03（Cyclone 2）"));
        }
    }
    Err("GameSir Cyclone 2 无有效回复".into())
}

fn mk(pct: u8, charging: bool, src: &str) -> RawReading {
    RawReading {
        percent: pct,
        state: if charging {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: format!("GameSir · {src}"),
    }
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    if iface.usage_page == 0xfff0 {
        cyclone2(api, iface, timeout_ms)
    } else {
        ff7a(api, iface, timeout_ms)
    }
}
