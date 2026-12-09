//! Solakaka SM809 Pro（ELAN 控制器）：被动帧，不需要命令。
//!
//! 000A:0000 输入集合上的 report 04：
//!   04 LL 01 01 PP CC …
//!   LL = 1 表示鼠标当前走这条链路（插线时接收器会继续发 LL = 0 的旧帧）
//!   PP = 电量%，CC = 1 表示正在线缆充电
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1500) as u64);
    let mut stale: Option<u8> = None;
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 8, remain.min(600)) {
            let d = match strip_rid(&resp, 0x04) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 12 || d[2] != 0x01 || d[3] != 0x01 {
                continue;
            }
            if d[1] > 1 || d[4] > 100 || d[5] > 1 {
                continue;
            }
            if d[1] == 0 {
                stale = Some(d[4]);
                continue;
            }
            return Ok(RawReading {
                percent: d[4],
                state: if d[5] == 1 {
                    BatteryState::Charging
                } else if d[4] >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "Solakaka · 被动帧 04".into(),
            });
        }
    }
    match stale {
        Some(_) => Err("Solakaka：接收器只发旧帧（LL=0），鼠标已关机或切到线缆".into()),
        None => Err("Solakaka 未收到电量帧".into()),
    }
}
