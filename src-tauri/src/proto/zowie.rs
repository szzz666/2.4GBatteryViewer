//! BenQ ZOWIE 无线鼠标（VID 04A5）：社区逆向的只读电量命令。
//!
//!   EC-CW 系（接收器 8006 / 线缆 8005）：无编号 64 字节输出报告 [A5 03]
//!     回复 [mV lo][mV hi][电量]…，mV = 0 表示鼠标没连上；电量字段 1..100 才直接采信，否则按电压估算
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn percent_from_mv(mv: i32) -> u8 {
    // 3.3 V → 0%，4.2 V → 100%
    let p = (mv - 3300) * 100 / 900;
    p.clamp(0, 100) as u8
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(3)];
    req[0] = 0xa5;
    req[1] = 0x03;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let cable = iface.product_id == 0x8005;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            if resp.len() < 3 {
                continue;
            }
            let mv = resp[0] as i32 | ((resp[1] as i32) << 8);
            let pct = if (1..=100).contains(&resp[2]) { resp[2] } else { percent_from_mv(mv) };
            if mv == 0 && !cable && pct == 0 {
                return Err("ZOWIE：接收器在，鼠标未连接".into());
            }
            return Ok(RawReading {
                percent: pct,
                state: if cable || mv >= 4250 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: if (3000..=4500).contains(&mv) { Some(mv as u16) } else { None },
                source: format!("ZOWIE · A5 03（{mv} mV）"),
            });
        }
    }
    Err("ZOWIE 无有效回复".into())
}
