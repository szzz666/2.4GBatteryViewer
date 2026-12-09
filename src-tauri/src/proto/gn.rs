//! Jabra / Poly（GN Protocol，GNP）：FF00 页 usage 05 或 01 的厂商集合，report 05、64 字节。
//!
//!   查询 [05][dst][src 00][seq][40|len][class][op][payload]，len = report id 之后的字节数
//!   回复 [05][dst 00][src][seq][C0|len][class][op][payload]；class FE = NAK
//! 地址：08 = 耳机自己的 USB 线缆，01 = Jabra Link 接收器，04 = 接收器后面的耳机
//! 电量 = class 0x12 / op 0x02，载荷 [flags][level]：flags bit0 = 充电
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

fn query(h: &hidapi::HidDevice, iface: &HidInterface, dst: u8, class: u8, op: u8) -> Option<Vec<u8>> {
    let len = (iface.output_len as usize).max(64);
    let mut req = vec![0u8; len];
    req[0] = 0x05;
    req[1] = dst;
    req[2] = 0x00;
    req[3] = 0x01; // seq
    req[4] = 0x42; // 0x40 | 2（class + op 两个字节）
    req[5] = class;
    req[6] = op;
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(400);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 3, remain.min(300)) {
            if resp.len() < 8 || resp[0] != 0x05 {
                continue;
            }
            if resp[5] == class && resp[6] == op {
                return Some(resp.to_vec());
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    // 先按「耳机自己的线缆」地址 08 试，再按「接收器后面的耳机」地址 04
    for dst in [0x08u8, 0x04, 0x01] {
        if let Some(r) = query(&h, iface, dst, 0x12, 0x02) {
            let flags = r[7];
            let level = r[8];
            if level <= 100 {
                let charging = flags & 0x01 != 0;
                return Ok(RawReading {
                    percent: level,
                    state: if charging {
                        BatteryState::Charging
                    } else if level >= 100 {
                        BatteryState::Full
                    } else {
                        BatteryState::Discharging
                    },
                    voltage_mv: None,
                    source: format!("GN Protocol · addr {dst:02X} class 12/02"),
                });
            }
        }
    }
    Err("GN Protocol：耳机没有应答（可能关机或不在接收器后）".into())
}
