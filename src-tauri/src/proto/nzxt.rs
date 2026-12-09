//! NZXT Lift Elite Wireless（1E71:2101 接收器 / 1E71:2129 线缆）：
//! FFCA:0001 上的 64 字节报告。
//!   请求 4E 02 81 00 B0 00 …（02 = 鼠标、81 = 读属性、B0 = 遥测）
//!   回复 4E 02 97 …：bytes 17..18 = 电量%（小端）、8..9 = 电芯 mV（大端）、22 bit0 = 在充电线上
//! 接收器会先回一帧 4E E5 应答，跳过即可。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(64)];
    req[1] = 0x4e;
    req[2] = 0x02;
    req[3] = 0x81;
    req[5] = 0xb0;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(400)) {
            let d = match strip_rid(&resp, 0x4e) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 27 || d[1] == 0xe5 || d[1] != 0x02 || d[2] != 0x97 {
                continue;
            }
            let level = d[17] as u16 | ((d[18] as u16) << 8);
            if level > 100 {
                continue;
            }
            let mv = ((d[8] as u16) << 8) | d[9] as u16;
            let charging = d[22] & 0x01 != 0;
            return Ok(RawReading {
                percent: level as u8,
                state: if charging {
                    BatteryState::Charging
                } else if level >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: if (3000..=4500).contains(&mv) { Some(mv) } else { None },
                source: "NZXT · 4E 02 81 B0".into(),
            });
        }
    }
    Err("NZXT 接收器无回复（鼠标关机，或 NZXT CAM 占着接收器）".into())
}
