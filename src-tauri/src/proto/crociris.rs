//! CROCIRIS X7（36F9:AA20「X7 Receiver 8K」）：FF0A:0001 上的 AA/55 帧。
//!
//!   请求 AA 12 00 00 …（cmd 0x12 = GetDeviceStatus，空载荷）
//!   回复 55 12 <len> 00 <payload…>：payload[0] = 1 充电、payload[1] = 电量%、payload[2] = 满、
//!         payload[3] & 0x0F = 链路方式（1 = 鼠标通过本接收器连接）
//! 鼠标休眠时接收器仍应答但电量为 0——工作中鼠标不可能 0%，所以 0 当作"没读到"。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(5)];
    req[0] = 0x00;
    req[1] = 0xaa;
    req[2] = 0x12;
    req[3] = 0x00;
    req[4] = 0x00;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(900) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            let d = match strip_rid(&resp, 0x55) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 6 || d[1] != 0x12 {
                continue;
            }
            let len = d[2] as usize;
            if len < 2 || d.len() < 4 + len {
                continue;
            }
            let charging = d[4] == 1;
            let pct = d[5];
            if d[4] > 1 || pct == 0 || pct > 100 {
                continue;
            }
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
                source: "CROCIRIS · AA 12".into(),
            });
        }
    }
    Err("CROCIRIS 接收器无回复（鼠标休眠时会报 0%，已按未读取处理）".into())
}
