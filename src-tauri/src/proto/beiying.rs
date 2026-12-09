//! BeiYing 协议（EWEADN 前行者 S7/S9 系与 Royal Kludge M3 共用）：
//! 64 字节 Feature Report，report id 3。
//!
//! 请求 03 <sum> 50 <sn> <cmd> <sub> 00…   sum = 第 1..63 字节和的低 8 位
//! 回复 03 50 <ack> <len> <sn> <…>，ack 必须为 0，data 从第 6 字节开始
//!   4F 81（读电量）：data[0] 的 bit7 = 充电、bit0..6 = 电量
//!   47 00（接收器查询鼠标是否在线）：data[0] == 1 表示在线
//! RK 版把序号设为 2（回复第 4 字节必须回显、第 5 字节必须为 1）。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

const RID: u8 = 0x03;

fn query(h: &hidapi::HidDevice, rk: bool, cmd: u8, sub: u8) -> Option<Vec<u8>> {
    let sn: u8 = if rk { 0x02 } else { 0x00 };
    let mut req = vec![0u8; 64];
    req[0] = RID;
    req[2] = 0x50;
    req[4] = sn;
    req[5] = cmd;
    req[6] = sub;
    let sum: u32 = req.iter().skip(1).map(|b| *b as u32).sum();
    req[1] = (sum & 0xff) as u8;
    h.send_feature_report(&req).ok()?;

    let mut buf = vec![0u8; 64];
    for attempt in 0..3 {
        let wait = if rk && attempt == 0 { 200 } else { 100 };
        std::thread::sleep(std::time::Duration::from_millis(wait));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = RID;
        if h.get_feature_report(&mut buf).is_err() || buf.len() < 8 || buf[0] != RID {
            continue;
        }
        if buf[2] != 0 || buf[4] != sn {
            continue;
        }
        if rk && buf[5] != 1 {
            continue;
        }
        let len = buf[3] as usize;
        if len == 0 || 6 + len > buf.len() {
            continue;
        }
        return Some(buf[6..6 + len].to_vec());
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let pid = iface.product_id;
    let rk = matches!(pid, 0x1019 | 0x102A);
    // 接收器（1026 / 1033 / 103D / 1055）先问一次鼠标是否在线
    let link_check = matches!(pid, 0x1026 | 0x1033 | 0x103D | 0x1055);
    let h = open(api, &iface.path)?;
    if link_check {
        match query(&h, rk, 0x47, 0x00) {
            Some(d) if d.first() == Some(&1) => {}
            Some(_) => return Err("BeiYing：接收器在，但鼠标未连接（关机或超出范围）".into()),
            None => return Err("BeiYing：在线状态查询无回复".into()),
        }
    }
    let data = query(&h, rk, 0x4f, 0x81).ok_or_else(|| "BeiYing 电量查询无回复".to_string())?;
    let raw = *data.first().ok_or_else(|| "BeiYing 回复为空".to_string())?;
    let level = raw & 0x7f;
    if level > 100 {
        return Err("BeiYing 回复电量越界".into());
    }
    Ok(RawReading {
        percent: level,
        state: if raw & 0x80 != 0 {
            BatteryState::Charging
        } else if level >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: "BeiYing · 4F 81".into(),
    })
}
