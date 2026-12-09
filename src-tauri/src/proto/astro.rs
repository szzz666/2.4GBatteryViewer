//! ASTRO A50 / A20 基站（Logitech 046D 与 9886 两个 VID）：
//! 厂商集合 FF32 / FF31 上的 usage 0074，64 字节、报告 ID 02。
//!
//!   A50 X（046D:0B0B）/ A50 Gen 5（046D:0B1C）：
//!     请求 [02 0C 03 00 06 0C]，回复 [02 0C len 00 06 handle percent … charging]
//!     电量 = reply[6]，充电 = reply[8] 非零
//!   A50 Gen 3/4、A20（9886）：
//!     请求 [02 <cmd>]，回复 [02 <status> <len> <payload…>]，status 0x02 正常、0x01 出错
//!     cmd 0x7C 电量：payload[0] 的 bit7 充电、bit0..6 电量
//!     cmd 0x54 状态：payload[0] bit0 = 在底座上
//!     A50 Gen 3 不接受 0x7C，改用 0x72 读 UI：四组 [02][field][value][00]，field 04 那组在 data[12..15]
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn send_query(h: &hidapi::HidDevice, iface: &HidInterface, cmd: &[u8], timeout_ms: i32) -> Option<Vec<u8>> {
    let mut req = vec![0u8; (iface.output_len as usize).max(64)];
    req[0] = 0x02;
    req[1..1 + cmd.len()].copy_from_slice(cmd);
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(400) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 3, remain.min(300)) {
            if let Some(d) = strip_rid(&resp, 0x02) {
                return Some(d.to_vec());
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;

    // A50 X / Gen 5：固定帧
    if let Some(d) = send_query(&h, iface, &[0x0c, 0x03, 0x00, 0x06, 0x0c], timeout_ms) {
        if d.len() >= 9 && d[0] == 0x0c && d[2] != 0 {
            let pct = d[5];
            if pct <= 100 {
                let charging = d[7] != 0;
                return Ok(RawReading {
                    percent: pct,
                    state: if charging {
                        BatteryState::Charging
                    } else if pct >= 100 {
                        BatteryState::Full
                    } else {
                        BatteryState::Discharging
                    },
                    voltage_mv: None,
                    source: "ASTRO · 02 0C（A50 X/Gen 5）".into(),
                });
            }
        }
    }

    // 老基站：0x7C 电量，0x54 状态（是否在底座上）
    let docked = send_query(&h, iface, &[0x54], timeout_ms)
        .map(|d| d.len() > 3 && (d[3] & 0x01) != 0)
        .unwrap_or(false);
    if let Some(d) = send_query(&h, iface, &[0x7c], timeout_ms) {
        if d.len() > 3 && d[1] != 0x01 {
            let bat = d[3];
            let pct = bat & 0x7f;
            if pct <= 100 {
                let charging = (bat & 0x80) != 0 || (docked && pct < 100);
                return Ok(RawReading {
                    percent: pct,
                    state: if charging {
                        BatteryState::Charging
                    } else if pct >= 100 {
                        BatteryState::Full
                    } else {
                        BatteryState::Discharging
                    },
                    voltage_mv: None,
                    source: format!("ASTRO · 02 7C（{}）", if docked { "在底座" } else { "2.4G" }),
                });
            }
        }
    }

    // A50 Gen 3：0x72 读 UI 组，field 04 给电量
    if let Some(d) = send_query(&h, iface, &[0x72, 0x01, 0x01], timeout_ms) {
        let base = if d.len() >= 16 { 12 } else { 0 };
        if d.len() >= base + 4 && d[base + 1] == 0x04 {
            let v = d[base + 2];
            let pct = v & 0x7f;
            if pct <= 100 {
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
                    source: "ASTRO · 02 72（Gen 3 UI）".into(),
                });
            }
        }
    }
    Err("ASTRO 基站无有效回复（耳机可能关机）".into())
}
