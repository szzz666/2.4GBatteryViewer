//! NuPhy WH80（19F5:A011）：NuPhyIO SDK 固件。
//!
//! 无编号 64 字节报告（usage 0001:0000，interface 1）：
//!   请求 55 05 00 21 01 20 00 00 …
//!   回复 AA 05 00 <校验> 01 20 00 00 <值> …，校验 = 第 4..63 字节和的低 8 位
//! 值：bit7 = 充电，bit0..6 = 电量（WH80 只上报 10% 档）。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 8);
    let mut req = vec![0u8; iface.output_len.max(9) as usize];
    req[0] = 0x00;
    req[1] = 0x55;
    req[2] = 0x05;
    req[3] = 0x00;
    req[4] = 0x21;
    req[5] = 0x01;
    req[6] = 0x20;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;

    for resp in read_reports(&h, 8, timeout_ms.max(400)) {
        let d = match strip_rid(&resp, 0xaa) {
            Some(d) => d,
            None => continue,
        };
        if d.len() < 9 || d[1] != 0x05 || d[4] != 0x01 || d[5] != 0x20 {
            continue;
        }
        let sum: u32 = d.iter().skip(4).map(|b| *b as u32).sum();
        if (sum & 0xff) as u8 != d[3] {
            continue;
        }
        let value = d[8];
        let percent = (value & 0x7f).min(100);
        return Ok(RawReading {
            percent,
            state: if value & 0x80 != 0 {
                BatteryState::Charging
            } else if percent >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: None,
            source: "NuPhyIO · 55 05 21".into(),
        });
    }
    Err("NuPhy 协议无有效回复".into())
}
