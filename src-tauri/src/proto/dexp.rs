//! DEXP GS Flare（32C2:0027「2.4G Wireless Receiver」）：FF0F:0001 上的 report 0E。
//!
//!   请求 输出 [0E 20 00 …]（16 字节）
//!   回复 输入 [0E 20 03 15 45 00 1C 48 <level> <link> …]（32 字节）
//!        level：bit7 充电、bit0..6 电量%；link：bit7 表示鼠标已连上接收器
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(16)];
    req[0] = 0x0e;
    req[1] = 0x20;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(400)) {
            let d = match strip_rid(&resp, 0x0e) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 10 || d[1] != 0x20 {
                continue;
            }
            let linked = d[9] & 0x80 != 0;
            let raw = d[8];
            let pct = raw & 0x7f;
            if pct > 100 {
                continue;
            }
            if !linked {
                return Err("DEXP：接收器在，但鼠标未连接".into());
            }
            return Ok(RawReading {
                percent: pct,
                state: if raw & 0x80 != 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "DEXP · 0E 20 状态".into(),
            });
        }
    }
    Err("DEXP 协议无有效回复".into())
}
