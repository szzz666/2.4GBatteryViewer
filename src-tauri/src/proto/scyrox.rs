//! Scyrox V12M（395A:0006 接收器）：FF00:0002 上输出报告 08 读取配置档。
//!
//!   请求：64 字节 [08][01]…[末字节 = 08 + 01 = 09]
//!   回复：一串 64 字节输入 08 帧（每个档一条，另有轴帧 23 / 25），最后一条 [3] = 0 结束
//!   活动档那条：[1] = 01、[3] != 0、[4] == [5]（档位）、[7] 为 DPI 段数 1..5、[62] = 0、电量在 [20]
//! 协议没有确认的充电位，所以不显示充电。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 6);
    let len = (iface.output_len as usize).max(64);
    let mut req = vec![0u8; len];
    req[0] = 0x08;
    req[1] = 0x01;
    req[len - 1] = 0x09; // 08 + 01 的低字节
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(800) as u64);
    let mut frames = 0;
    while std::time::Instant::now() < deadline && frames < 24 {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 1, remain.min(400)) {
            let d = match strip_rid(&resp, 0x08) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 63 || d[1] != 0x01 {
                continue;
            }
            frames += 1;
            if d[3] == 0 {
                // 结束帧：没有找到活动档
                break;
            }
            if d[4] != d[5] || !(1..=5).contains(&d[7]) || d[62] != 0 {
                continue;
            }
            let pct = d[20];
            if pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("Scyrox · 档位 {}/{}", d[4], d[7]),
            });
        }
    }
    Err("Scyrox 接收器无有效回复".into())
}
