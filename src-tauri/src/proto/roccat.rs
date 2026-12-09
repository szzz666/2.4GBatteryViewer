//! ROCCAT Syn Max Air（1E7D:3A3F）：Turtle Beach "Stellar Wireless" 平台。
//!
//! 接收器 FF00:0001 上发 8A 07 06 01，回 8A 83 06 02 LL 00 V1 V1 V2 V2 CC
//!   LL 粗档位 0..5（充电时 6）、V1 电压 mV（20 mV 分辨率）、CC = 1 表示充电/在底座上
//! 百分比由实测放电曲线换算出（充电时电压虚高，只按曲线估个大概并标注）。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

/// 实测放电曲线（mV → %），来自上游在一个整机上跑完整放电的结果
const CURVE: &[(i32, u8)] = &[
    (4080, 100), (4040, 97), (4000, 92), (3960, 86), (3920, 78), (3900, 74), (3880, 70),
    (3840, 66), (3820, 63), (3800, 60), (3780, 53), (3760, 45), (3740, 34), (3720, 26),
    (3700, 20), (3680, 15), (3660, 11), (3640, 7), (3600, 3), (3500, 0),
];

fn percent_from_mv(mv: i32) -> u8 {
    if mv >= CURVE[0].0 {
        return CURVE[0].1;
    }
    let last = CURVE[CURVE.len() - 1];
    if mv <= last.0 {
        return last.1;
    }
    for w in CURVE.windows(2) {
        let (a, b) = (w[0], w[1]);
        if mv <= a.0 && mv >= b.0 {
            let span = a.0 - b.0;
            if span <= 0 {
                return b.1;
            }
            return (b.1 as i32 + (mv - b.0) * (a.1 as i32 - b.1 as i32) / span) as u8;
        }
    }
    last.1
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; iface.output_len.max(5) as usize];
    req[0] = 0x00;
    req[1] = 0x8a;
    req[2] = 0x07;
    req[3] = 0x06;
    req[4] = 0x01;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 1, remain.min(400)) {
            let d = match strip_rid(&resp, 0x8a) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 10 || d[1] != 0x83 || d[2] != 0x06 {
                continue;
            }
            let level = d[4].min(5);
            let mv = d[6] as i32 | ((d[7] as i32) << 8);
            let charging = d.len() > 10 && d[10] == 0x01;
            let full = mv >= 4180;
            let percent = percent_from_mv(mv);
            let mut note = format!("{mv} mV · 档位 {level}/5");
            if charging {
                note.push_str(" · 充电中，百分比按曲线估算");
            }
            return Ok(RawReading {
                percent,
                state: if charging {
                    if full { BatteryState::Full } else { BatteryState::Charging }
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: if (3000..=4500).contains(&mv) { Some(mv as u16) } else { None },
                source: format!("ROCCAT Swarm · 8A 07 06 01（{note}）"),
            });
        }
    }
    Err("ROCCAT 接收器在，但耳机没有应答（关机或休眠）".into())
}
