//! Sony DualShock 4 / DualSense / DualSense Edge（054C）：电量就在普通输入报告里。
//!
//!   DualShock 4：USB 报告 01 的第 30 字节、蓝牙报告 11 的第 32 字节
//!                 bits0..3 = 档位、bit4 = 是否插线
//!   DualSense  ：USB 报告 01 的第 53 字节、蓝牙报告 31 的第 54 字节
//!                 bits0..3 = 档位（0..10）、bits4..7 = 状态（1 = 充电）
//! 蓝牙下控制器会先发精简报告，读一次校准特征报告（05）后才会发完整报告。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn is_ds4(pid: u16) -> bool {
    matches!(pid, 0x05c4 | 0x09cc | 0x0ba0)
}

fn is_dualsense(pid: u16) -> bool {
    matches!(pid, 0x0ce6 | 0x0df2)
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    // 蓝牙下先读一次校准报告，逼出完整输入报告
    let mut calib = vec![0u8; 64];
    calib[0] = 0x05;
    let _ = h.get_feature_report(&mut calib);

    let ds4 = is_ds4(iface.product_id);
    if !ds4 && !is_dualsense(iface.product_id) {
        return Err("Sony：不是已知的手柄 id".into());
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(900) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            let idx = if ds4 {
                match resp.first() {
                    Some(0x01) => 30,
                    Some(0x11) => 32,
                    _ => continue,
                }
            } else {
                match resp.first() {
                    Some(0x01) => 53,
                    Some(0x31) => 54,
                    _ => continue,
                }
            };
            if resp.len() <= idx {
                continue;
            }
            let b = resp[idx];
            let level = b & 0x0f;
            if level > 10 {
                continue;
            }
            let pct = level * 10;
            let charging = if ds4 { b & 0x10 != 0 } else { (b >> 4) == 1 };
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
                source: format!("Sony · 输入报告 0x{:02X}", resp[0]),
            });
        }
    }
    Err("Sony 手柄没有收到带电量字节的输入报告".into())
}
