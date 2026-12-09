//! Akko（38EE:000C / 000F）与 CHERRY（046A:00EA / 00E3）共用的 FF1C:0092 帧：
//!
//!   帧：[0] 报告 id 4，[1..2] 校验（小端）= sum(bytes[3..]) & 0xFFFF，[3] 类型，[4..] 载荷
//!   查询：类型 0x1A，载荷 03 00 00 55（只读状态请求）
//!   回复：[0] = 4、[3] = 0x1A、[8] = 电量%、[9] 非零表示在充电/USB 供电
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(32);
    let mut req = vec![0u8; len];
    req[0] = 0x04;
    req[3] = 0x1a;
    req[4] = 0x03;
    req[5] = 0x00;
    req[6] = 0x00;
    req[7] = 0x55;
    let sum: u32 = req[3..].iter().map(|b| *b as u32).sum();
    req[1] = (sum & 0xff) as u8;
    req[2] = ((sum >> 8) & 0xff) as u8;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(300)) {
            let d = match strip_rid(&resp, 0x04) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 10 || d[3] != 0x1a {
                continue;
            }
            let pct = d[8];
            if pct > 100 {
                continue;
            }
            let charging = d[9] != 0;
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
                source: "FF1C · 1A 03 00 00 55".into(),
            });
        }
    }
    Err("Akko / CHERRY 无有效回复".into())
}
