//! Incott G23 / G24 与 Wraith W1（PixArt 093A:522C 接收器 / 622C 线缆）：
//! 厂商集合 FF05:0001，报告 id 09。
//!
//! 鼠标自己推的状态帧（每几秒一次，醒着才推）：
//!   压缩布局：[1] 电量 | 充电<<7、[2] 回报率 | DPI 档<<4、[3] 去抖 | 槽位<<6
//!   老布局  ：[1] = 充电（非零）、[2] = 电量、[3] DPI 档、[4] 回报率
//! 线缆上可以直接查 Feature：09 89 → [2] 电量 | 充电<<7、[8] == 0x5A。
//! 接收器不会把 89 转发给鼠标，只会拿旧值应答，所以优先用推送帧。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

#[derive(Clone, Copy, PartialEq)]
enum Layout {
    Unknown,
    Packed,
    Old,
}

fn parse_push(r: &[u8], layout: &mut Layout) -> Option<(u8, bool)> {
    if r.len() < 8 || r[0] != 0x09 {
        return None;
    }
    let d = &r[1..];
    if d[..7].iter().all(|b| *b == 0) {
        return None;
    }
    let packed = (d[0] & 0x7f) <= 100 && (d[1] & 0x0f) <= 6 && (d[1] >> 4) <= 5 && (d[2] & 0x3f) <= 30;
    let old = d[0] <= 1 && d[1] <= 100 && d[2] <= 5 && d[3] <= 6 && d[5] == 0 && d[6] == 0;
    if !packed && !old {
        return None;
    }
    let use_layout = if packed != old {
        let l = if packed { Layout::Packed } else { Layout::Old };
        *layout = l;
        l
    } else if *layout != Layout::Unknown {
        *layout
    } else {
        Layout::Old
    };
    if use_layout == Layout::Old {
        Some((d[1], d[0] != 0))
    } else {
        Some((d[0] & 0x7f, (d[0] & 0x80) != 0))
    }
}

fn feature_query(h: &hidapi::HidDevice, iface: &HidInterface) -> Option<(u8, bool)> {
    let len = (iface.feature_len as usize).max(9);
    let mut req = vec![0u8; len];
    req[0] = 0x09;
    req[1] = 0x89;
    h.send_feature_report(&req).ok()?;
    std::thread::sleep(std::time::Duration::from_millis(30));
    let mut buf = vec![0u8; len];
    buf[0] = 0x09;
    let n = h.get_feature_report(&mut buf).ok()?;
    if n < 9 || buf[0] != 0x09 || buf[1] != 0x89 || buf[8] != 0x5a {
        return None;
    }
    let v = buf[2];
    Some((v & 0x7f, (v & 0x80) != 0))
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut layout = Layout::Unknown;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(800) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            if let Some(d) = strip_rid(&resp, 0x09) {
                if let Some((pct, charging)) = parse_push(d, &mut layout) {
                    return Ok(mk(pct, charging, "推送状态帧"));
                }
            }
        }
    }
    if let Some((pct, charging)) = feature_query(&h, iface) {
        return Ok(mk(pct, charging, "Feature 09 89（接收器缓存，可能滞后）"));
    }
    Err("Incott：没有收到状态帧，也没有 Feature 回复".into())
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
        source: format!("Incott · {src}"),
    }
}
