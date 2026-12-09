//! Logitech G735（046D:0AD8 LIGHTSPEED 接收器）：FF03:0001 上报告 F2（271 字节）包着
//! Centurion 风格的 HID++ 2.0 消息。
//!
//!   请求 F2 01 05 1E FA 82 40 CE 00 00 00 20 00 00 00 00 | idx  fn<<4|sw  参数…
//!   回复 F2 00 00 0C 1E 82 40 00 00 F2 00 len 00 00 00 00 | idx  fn<<4|sw  数据…
//!   根（index 0）getFeature(0x0104 CenturionBatterySoc) 给出电池特性的 index，
//!   再调该 index 的 function 0 → [电量][下一档][充电状态]（1 或 2 = 充电）
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

const REPORT: u8 = 0xf2;
const SW_ID: u8 = 0x0b;
const PAYLOAD: usize = 16;
const HEADER: [u8; 16] = [
    0xf2, 0x01, 0x05, 0x1e, 0xfa, 0x82, 0x40, 0xce, 0x00, 0x00, 0x00, 0x20, 0x00, 0x00, 0x00, 0x00,
];

fn call(h: &hidapi::HidDevice, iface: &HidInterface, idx: u8, fn_: u8, params: &[u8]) -> Option<Vec<u8>> {
    let mut req = HEADER.to_vec();
    let fnsw = (fn_ << 4) | SW_ID;
    req.push(idx);
    req.push(fnsw);
    req.extend_from_slice(params);
    let len = (iface.output_len as usize).max(PAYLOAD + 2 + params.len());
    let pad = len.saturating_sub(req.len());
    req.extend(std::iter::repeat(0u8).take(pad));
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for r in read_reports(h, 2, remain.min(400)) {
            if r.len() < PAYLOAD + 4 || r[0] != REPORT || r[1] != 0x00 {
                continue;
            }
            let m = &r[PAYLOAD..];
            if m[0] == idx && m[1] == fnsw {
                return Some(r[PAYLOAD + 2..].to_vec());
            }
            if m[0] == 0xff && m[1] == idx && m[2] == fnsw {
                return None;
            }
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let p = call(&h, iface, 0x00, 0x00, &[0x01, 0x04]).ok_or_else(|| "G735：getFeature(0x0104) 无回复".to_string())?;
    let idx = *p.first().ok_or_else(|| "G735：特性 index 为空".to_string())?;
    if idx == 0 {
        return Err("G735：耳机没有暴露电池特性（可能关机）".into());
    }
    let d = call(&h, iface, idx, 0x00, &[]).ok_or_else(|| "G735：电量特性无回复".to_string())?;
    let pct = *d.first().ok_or_else(|| "G735：回复为空".to_string())?;
    if pct > 100 {
        return Err("G735：电量越界".into());
    }
    let charging = d.len() >= 3 && (d[2] == 1 || d[2] == 2);
    Ok(RawReading {
        percent: pct,
        state: if charging {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: "Logitech G735 · Centurion F2".into(),
    })
}
