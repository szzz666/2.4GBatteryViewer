//! Semico（VID 1A2C）三模键盘的 AA 55 CC 33 厂商协议（interface 0、FF02:0002、65 字节）。
//!
//!   请求 [00 AA 55 CC 33 0E 00 …]（0x0E = 只读状态查询）
//!   回复 [AA 55 CC 33 0E 电量 状态]：电量 0..100，状态 0 = 离线、1..3 = 在线
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(7)];
    req[0] = 0x00;
    req[1] = 0xaa;
    req[2] = 0x55;
    req[3] = 0xcc;
    req[4] = 0x33;
    req[5] = 0x0e;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0xaa) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 7 || d[1] != 0x55 || d[2] != 0xcc || d[3] != 0x33 || d[4] != 0x0e {
                continue;
            }
            let pct = d[5];
            let state = d[6];
            if pct > 100 || state == 0 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if state >= 3 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("Semico · AA 55 CC 33 0E（状态 {state}）"),
            });
        }
    }
    Err("Semico：键盘没有应答状态查询".into())
}
