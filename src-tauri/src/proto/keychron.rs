//! Keychron：两类通道。
//!
//! 1. 键盘（Keychron Link 接收器或 KC_GET_BATTERY 补丁后的 QMK 固件）：
//!    FF60:0061 上的 33 字节（report id 0 + 32 字节）请求，req[1] = 命令
//!      B2 → 槽位表：r[1] 槽位数，每槽 5 字节（vid LE16、pid LE16、是否连接）
//!      A4 → 电量：r[1] = 电量%
//!    链路空闲后第一条会丢，重发一次。
//! 2. 鼠标（Launcher 协议）：无编号 64 字节写 [01 00 81 01 … 校验]，
//!    校验 = 0xA1 - sum(bytes 0..62)；8K 接收器把首字节改成 41。
//!    回复里带 vid/pid 与充电位、电量；4K 与 8K 的偏移不同，两种都试。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn link_query(h: &hidapi::HidDevice, len: usize, cmd: u8, timeout_ms: i32) -> Option<Vec<u8>> {
    let mut req = vec![0u8; len];
    req[0] = 0x00;
    req[1] = cmd;
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(300) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 2, remain.min(300)) {
            if let Some(d) = strip_rid(&resp, cmd) {
                if d.len() >= 2 {
                    return Some(d.to_vec());
                }
            }
        }
    }
    None
}

fn keyboard(h: &hidapi::HidDevice, iface: &HidInterface, timeout_ms: i32) -> Option<RawReading> {
    let len = (iface.output_len as usize).max(33);
    let slots = link_query(h, len, 0xb2, 300);
    let mut kb = iface.product_id;
    if let Some(s) = &slots {
        let count = (s[1] as usize).min(5);
        let mut found = None;
        for i in 0..count {
            let base = 2 + 5 * i;
            if base + 4 >= s.len() {
                break;
            }
            let vid = s[base] as u16 | ((s[base + 1] as u16) << 8);
            if vid == 0x3434 && s[base + 4] != 0 {
                found = Some(s[base + 2] as u16 | ((s[base + 3] as u16) << 8));
                break;
            }
        }
        kb = found?;
    }
    let r = link_query(h, len, 0xa4, 400).or_else(|| link_query(h, len, 0xa4, 400))?;
    let pct = r[1];
    if pct > 100 {
        return None;
    }
    let _ = kb;
    Some(RawReading {
        percent: pct,
        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: None,
        source: "Keychron Link · B2/A4".into(),
    })
}

fn mouse(h: &hidapi::HidDevice, iface: &HidInterface, timeout_ms: i32) -> Option<RawReading> {
    let len = (iface.output_len as usize).max(65);
    for first in [0x01u8, 0x41] {
        let mut payload = vec![0u8; len - 1];
        payload[0] = first;
        payload[2] = 0x81;
        payload[3] = 0x01;
        let plen = payload.len();
        let sum: u32 = payload[..plen - 1].iter().map(|b| *b as u32).sum();
        payload[plen - 1] = (0xa1u32.wrapping_sub(sum) & 0xff) as u8;
        let mut req = vec![0x00u8];
        req.extend_from_slice(&payload);
        drain(h, 2);
        if h.write(&req).is_err() {
            continue;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(400) as u64);
        while std::time::Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
            for resp in read_reports(h, 3, remain.min(300)) {
                let d = match strip_rid(&resp, first) {
                    Some(d) => d,
                    None => continue,
                };
                if d.len() < 12 || d[3] != 0x01 {
                    continue;
                }
                // 4K / 8K 两种偏移都试，取第一个合理的
                for (state_i, pct_i) in [(5usize, 6usize), (9, 10)] {
                    if d.len() <= pct_i || d.len() <= state_i {
                        continue;
                    }
                    let pct = d[pct_i];
                    if pct == 0 || pct > 100 {
                        continue;
                    }
                    let charging = d[state_i] != 0;
                    return Some(RawReading {
                        percent: pct,
                        state: if charging {
                            BatteryState::Charging
                        } else if pct >= 100 {
                            BatteryState::Full
                        } else {
                            BatteryState::Discharging
                        },
                        voltage_mv: None,
                        source: format!("Keychron Launcher · {first:02X} 帧"),
                    });
                }
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let is_kb = iface.usage_page == 0xff60 && iface.usage == 0x0061;
    let out = if is_kb {
        keyboard(&h, iface, timeout_ms)
    } else {
        mouse(&h, iface, timeout_ms).or_else(|| keyboard(&h, iface, timeout_ms))
    };
    out.ok_or_else(|| "Keychron 无有效回复（键盘可能是出厂固件，不答电量查询）".to_string())
}
