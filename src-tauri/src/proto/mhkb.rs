//! MCHOSE 现款无线键盘（3837:3033 等）的 "GLW" 帧，走无编号 64 字节集合 0001:0000。
//!
//!   请求 [55 <cmd> 00 <校验> <size> <off lo> <off hi> 00 …]
//!        校验 = (size + offset + 载荷) & 0xFF；纯读没有载荷
//!   回复 同样的头，flag = 0xAA，载荷从第 8 字节起
//!   电量 = "func config" 读（命令 0x05、偏移 0、长度 56）：载荷[32] 的 bit7 充电、bit0..6 电量
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(64);
    let size: u8 = 56;
    let mut req = vec![0u8; len];
    req[0] = 0x55;
    req[1] = 0x05;
    req[2] = 0x00;
    req[3] = size & 0xff; // size + offset(0) + 无载荷
    req[4] = size;
    req[5] = 0x00;
    req[6] = 0x00;
    req[7] = 0x00;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(700) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            let d = match strip_rid(&resp, 0xaa) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 41 || d[1] != 0x05 {
                continue;
            }
            let v = d[40];
            let pct = v & 0x7f;
            if pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if v & 0x80 != 0 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "MCHOSE GLW · func config 05".into(),
            });
        }
    }
    Err("MCHOSE GLW 键盘无有效回复（可能在别的模式或休眠）".into())
}
