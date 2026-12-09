//! SONiX 无线键盘接收器（AJAZZ / Epomaker / ATK / NuPhy Air75V2 / RK / MSI FORGE 等 40+ 型号）
//!
//! 集合 FF60:0061，33 字节（report id 0 + 32 字节载荷）：
//!   请求 20 01 00 … <末字节 = 前 31 字节和>
//!   回复 20 01 00 <电量> …
//! 0C45 系接收器（AK980 V2 / AK820 Max Plus）在 20 01 不回电量时，改用 AJAZZ 网页驱动的
//! GET_DEVICE_INFO（AA 10 18 <addr> <last>）读两段 24 字节：拼起来 [16] 工作模式、[17] 电量、[18] 充电。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

const LEN: usize = 33;

fn sum_of(buf: &[u8], from: usize, n: usize) -> u8 {
    let mut s: u32 = 0;
    for b in buf.iter().skip(from).take(n) {
        s += *b as u32;
    }
    (s & 0xff) as u8
}

fn query_level(h: &hidapi::HidDevice, iface: &HidInterface, timeout_ms: i32) -> Option<u8> {
    let len = (iface.output_len as usize).max(LEN);
    let mut req = vec![0u8; len];
    req[1] = 0x20;
    req[2] = 0x01;
    req[3] = 0x00;
    req[len - 1] = sum_of(&req, 1, len - 2);
    drain(h, 2);
    if h.write(&req).is_err() {
        return None;
    }
    for resp in read_reports(h, 4, timeout_ms.clamp(150, 500)) {
        if let Some(d) = strip_rid(&resp, 0x20) {
            if d.len() >= 4 && d[1] == 0x01 && d[2] == 0x00 {
                return Some(d[3]);
            }
        }
    }
    None
}

fn read_info_packet(h: &hidapi::HidDevice, iface: &HidInterface, addr: u16, last: bool) -> Option<[u8; 24]> {
    let len = (iface.output_len as usize).max(LEN);
    let mut req = vec![0u8; len];
    req[1] = 0xaa;
    req[2] = 0x10;
    req[3] = 24;
    req[4] = (addr & 0xff) as u8;
    req[5] = (addr >> 8) as u8;
    req[7] = if last { 1 } else { 0 };
    drain(h, 2);
    h.write(&req).ok()?;
    for resp in read_reports(h, 4, 300) {
        if let Some(d) = strip_rid(&resp, 0x55) {
            if d.len() >= 32 && d[1] == 0x10 && d[2] == 24 && d[3] == req[4] && d[4] == req[5] {
                let mut out = [0u8; 24];
                out.copy_from_slice(&d[8..32]);
                return Some(out);
            }
        }
    }
    None
}

/// 0C45 系：两段 GET_DEVICE_INFO 拼成 48 字节
fn query_device_info(h: &hidapi::HidDevice, iface: &HidInterface) -> Option<(u8, bool)> {
    let a = read_info_packet(h, iface, 0, false)?;
    let b = read_info_packet(h, iface, 24, true)?;
    let mut info = [0u8; 48];
    info[..24].copy_from_slice(&a);
    info[24..].copy_from_slice(&b);
    if info[16] > 3 || info[17] < 1 || info[17] > 100 {
        return None;
    }
    Some((info[17], info[18] != 0))
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    // 链路刚唤醒时第一条请求可能没人应答，重试一次
    let mut level = query_level(&h, iface, timeout_ms).or_else(|| query_level(&h, iface, timeout_ms));
    let mut charging = false;
    if level.unwrap_or(0) == 0 {
        if let Some((lv, chg)) = query_device_info(&h, iface) {
            level = Some(lv);
            charging = chg;
        }
    }
    let level = level.ok_or_else(|| "SONiX 接收器没有回报电量（键盘可能在别的模式或已休眠）".to_string())?;
    if level > 100 {
        return Err("SONiX 回复电量越界".into());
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
        source: "SONiX · 20 01 / 10 18".into(),
    })
}
