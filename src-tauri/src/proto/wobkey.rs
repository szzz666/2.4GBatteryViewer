//! Wobkey Rainy75 V2（36B0:3071 接收器 / 36B0:3075 线缆）：FF60:0061 上的 256 字节无编号报告。
//!
//!   帧：BE <命令> <长度> <载荷…> ED，补零到报告长度
//!   使能：BE 93 05 01 ED
//!   遥测：BE BB 06 <电量> <充电> ED（约每 5 秒推一次，充电 0 = 未充电）
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(256);
    let mut req = vec![0u8; len];
    req[0] = 0xbe;
    req[1] = 0x93;
    req[2] = 0x05;
    req[3] = 0x01;
    req[4] = 0xed;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1200) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(400)) {
            let d = match strip_rid(&resp, 0xbe) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 6 || d[1] != 0xbb || d[2] != 0x06 {
                continue;
            }
            let pct = d[3];
            if pct > 100 {
                continue;
            }
            let charging = d[4] != 0;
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
                source: "Rainy75 V2 · BE BB 遥测".into(),
            });
        }
    }
    Err("Wobkey：没有收到遥测帧（键盘可能休眠）".into())
}
