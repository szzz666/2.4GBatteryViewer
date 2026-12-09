//! MCHOSE G3 V2（3837:4245 接收器 / 3837:418C 线缆）：FF01:0010 上的输出报告。
//!
//!   请求 [00][55 30 A5 0B 2E 01 01 01 00 00]（report id 0 + 64 字节载荷）
//!   回复 [AA 30 …]：byte 8 = 电量%、byte 9 = 充电（1 = 是）
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(11)];
    req[0] = 0x00;
    req[1] = 0x55;
    req[2] = 0x30;
    req[3] = 0xa5;
    req[4] = 0x0b;
    req[5] = 0x2e;
    req[6] = 0x01;
    req[7] = 0x01;
    req[8] = 0x01;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0xaa) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 10 || d[1] != 0x30 {
                continue;
            }
            let pct = d[8];
            if pct == 0 || pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if d[9] != 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "MCHOSE G3 · 55 30 A5 0B".into(),
            });
        }
    }
    Err("MCHOSE G3 无有效回复".into())
}
