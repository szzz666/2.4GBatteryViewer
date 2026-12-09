//! Fractal Design Scape 耳机（VID 36BC）：FF00:0001 上的 64 字节厂商集合。
//!
//!   请求 输出报告 02：[02][设备类型 11 = 接收器 / F1 = 耳机][21 = GET_DEVICE_STATE]
//!   回复 输入报告 02：回显类型与命令，[4] = 1 表示在线，
//!        [15] = 电量%、[23] = 1 表示插在 USB-C 线缆上
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn get_state(h: &hidapi::HidDevice, iface: &HidInterface, ty: u8, timeout_ms: i32) -> Option<Vec<u8>> {
    let len = (iface.output_len as usize).max(3);
    let mut req = vec![0u8; len];
    req[0] = 0x02;
    req[1] = ty;
    req[2] = 0x21;
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(400) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 3, remain.min(300)) {
            if let Some(d) = strip_rid(&resp, 0x02) {
                if d.len() >= 24 && d[1] == ty && d[2] == 0x21 {
                    return Some(d.to_vec());
                }
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    for ty in [0x11u8, 0xf1] {
        if let Some(r) = get_state(&h, iface, ty, timeout_ms) {
            if r[4] != 1 {
                continue;
            }
            let pct = r[15];
            if pct > 100 {
                continue;
            }
            let charging = r[23] == 1;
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
                source: format!("Fractal Scape · 02 {:02X} 21", ty),
            });
        }
    }
    Err("Fractal Scape：接收器不应答（耳机可能关机或在充电座上）".into())
}
