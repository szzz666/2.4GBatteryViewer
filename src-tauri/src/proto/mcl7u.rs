//! MCHOSE L7 Ultra+ 等 5253 系接收器：FF01:0001 上的 Feature 报告 0x12（65 字节），
//! 载荷整体取反（^0xFF，连补零也取反）。
//!
//!   请求 [12][F9 = 06 ^ FF][其余字节 0xFF]
//!   回复 [12][F9][取反后的载荷]，解出 p[0..1] 配对 VID、p[2..3] 型号、p[8] 标志、
//!        p[9] 电量、p[10] 充电；载荷全 0 表示鼠标休眠。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

const REPORT: u8 = 0x12;
const CMD: u8 = 0x06;

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let len = (iface.feature_len as usize).max(65);
    let mut req = vec![0xffu8; len];
    req[0] = REPORT;
    req[1] = CMD ^ 0xff;
    let mut state: i32 = -1;
    let mut level: u8 = 0;
    let mut charging = false;
    let mut flags: u8 = 0;
    for attempt in 0..5 {
        if attempt > 0 {
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        if h.send_feature_report(&req).is_err() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(120));
        let mut buf = vec![0u8; len];
        buf[0] = REPORT;
        if h.get_feature_report(&mut buf).is_err() {
            continue;
        }
        if buf.len() < 13 || buf[0] != REPORT || buf[1] != CMD ^ 0xff {
            continue;
        }
        let p: Vec<u8> = buf[2..13].iter().map(|b| b ^ 0xff).collect();
        if p.iter().all(|b| *b == 0) {
            state = state.max(0);
            continue;
        }
        level = p[9];
        charging = p[10] != 0;
        flags = p[8];
        if level <= 100 {
            state = 1;
        }
    }
    if state < 0 {
        return Err("MCHOSE 0x12：接收器不应答该协议".into());
    }
    if state == 0 {
        return Err("MCHOSE 0x12：鼠标休眠（载荷为空）".into());
    }
    Ok(RawReading {
        percent: level,
        state: if charging {
            BatteryState::Charging
        } else if level >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: format!("MCHOSE 0x12 · 标志 {flags}"),
    })
}
