//! GameSir Tarantula Pro / NovaPro（SAPJoy 设备信息帧）：
//! FFA0:0001，输出报告 07（32 字节）、输入报告 06（64 字节）。
//!
//!   请求 07 03 0A 01（补零到 32 字节）
//!   回复 [0]=06 [1]=len [2]=0A [3]=01 [4]=id [5..6]=固件 [7..12]=MAC
//!        [13] = 电量（0..100，0xFF 表示在充电线/底座上）
//! 3537:103E 被 Tarantula Pro 与 NovaPro 共用，两者都答这一帧。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (iface.output_len as usize).max(32)];
    req[0] = 0x07;
    req[1] = 0x03;
    req[2] = 0x0a;
    req[3] = 0x01;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x06) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 15 || d[2] != 0x0a || d[3] != 0x01 {
                continue;
            }
            let raw = d[13];
            if raw == 0xff {
                return Err("SAPJoy：手柄在充电线/底座上，固件不提供百分比".into());
            }
            if raw > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: raw,
                state: if raw >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                voltage_mv: None,
                source: format!("SAPJoy · 07 03 0A 01（id {}）", d[4]),
            });
        }
    }
    Err("SAPJoy 设备信息帧无回复".into())
}
