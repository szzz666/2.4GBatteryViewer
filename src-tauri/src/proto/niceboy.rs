//! Niceboy MW400（248A:FA02 接收器）：0001:0000 上的 33 字节 report 05。
//!
//!   请求 [05 24 FA 48 …]
//!   回复 [05 xx FA 48 lo hi charging …]（[3] 必须是 48）
//!   原始值 raw = lo | hi << 8，毫伏 = raw × 990 / 240，再按官方 10% 档位表换算百分比
//!   lo、hi、charging 全为 0 表示鼠标未连接
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn percent_from_mv(mv: i32) -> u8 {
    const MV: [i32; 9] = [4200, 4100, 4000, 3900, 3800, 3700, 3500, 3400, 3200];
    const PCT: [u8; 9] = [100, 90, 80, 70, 60, 50, 40, 30, 20];
    for i in 0..MV.len() {
        if mv >= MV[i] {
            return PCT[i];
        }
    }
    10
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(33)];
    req[0] = 0x05;
    req[1] = 0x24;
    req[2] = 0xfa;
    req[3] = 0x48;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 3, remain.min(300)) {
            let d = match strip_rid(&resp, 0x05) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 7 || d[2] != 0xfa || d[3] != 0x48 {
                continue;
            }
            let lo = d[4] as u32;
            let hi = d[5] as u32;
            let charging = d[6] != 0;
            if lo == 0 && hi == 0 && !charging {
                return Err("Niceboy：接收器在，鼠标未连接".into());
            }
            let raw = lo | (hi << 8);
            let mv = (raw as i32) * 990 / 240;
            let pct = percent_from_mv(mv);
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
                source: format!("Niceboy MW400 · {mv} mV"),
            });
        }
    }
    Err("Niceboy 协议无有效回复".into())
}
