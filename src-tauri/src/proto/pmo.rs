//! 36B0「Wireless 2.4G Dongle」接收器 / PMO Hub 键盘：FF60:0061 上的 32 或 64 字节裸 HID 通道。
//!
//! PMO Hub 固件（Wave 75 RGB / Aurora 80 / PMO P75 / PMO 80）：
//!   START_COMM  AA 10 00 00 <len>   len = 载荷 - 8（接收器 0x18、线缆 0x38）
//!   GET_BATTERY AA 30 00 00 18      回复载荷 [7] = 0x55 成功、[8] = 电量
//!   STOP_COMM   AA 11 00 00 <len>
//! VIA 固件（URX Core75 / EVO80）：[08 00 07] 自定义取值（channel 0 / value 7），回复 [08 00 07 电量]
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

/// 发一帧并等到开头匹配 echo 的回复（跳过键盘的状态推送）
fn ask(h: &hidapi::HidDevice, req: &[u8], echo: &[u8], ms: i32) -> Option<Vec<u8>> {
    drain(h, 2);
    h.write(req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(ms.max(100) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 3, remain.min(ms.max(100))) {
            if let Some(d) = strip_rid(&resp, echo[0]) {
                if d.len() >= echo.len() + 6 && d[..echo.len()] == *echo {
                    return Some(d.to_vec());
                }
            }
        }
    }
    None
}

fn pmo_frame(payload: usize, cmd: u8, len: u8) -> Vec<u8> {
    let mut f = vec![0u8; 1 + payload];
    f[1] = 0xaa;
    f[2] = cmd;
    f[3] = 0x00;
    f[4] = 0x00;
    f[5] = len;
    f
}

fn pmo_ok(r: &[u8]) -> bool {
    r.len() > 8 && r[7] == 0x55
}

fn pmo_query(h: &hidapi::HidDevice, iface: &HidInterface) -> Option<u8> {
    let payload = (iface.output_len as usize).saturating_sub(1).max(32);
    let len = (payload - 8) as u8;
    let start_echo = [0xaa, 0x10, 0x00, 0x00];
    let mut start = ask(h, &pmo_frame(payload, 0x10, len), &start_echo, 600);
    if start.is_none() {
        start = ask(h, &pmo_frame(payload, 0x10, len), &start_echo, 600);
    }
    let start = start?;
    if !pmo_ok(&start) {
        let _ = ask(h, &pmo_frame(payload, 0x11, len), &[0xaa, 0x11, 0x00, 0x00], 300);
        return None;
    }
    let bat = ask(h, &pmo_frame(payload, 0x30, 0x18), &[0xaa, 0x30, 0x00, 0x00], 600);
    let level = bat.filter(|b| pmo_ok(b) && b[8] <= 100).map(|b| b[8]);
    let _ = ask(h, &pmo_frame(payload, 0x11, len), &[0xaa, 0x11, 0x00, 0x00], 600);
    level
}

fn via_query(h: &hidapi::HidDevice, iface: &HidInterface) -> Option<u8> {
    let mut req = vec![0u8; (iface.output_len as usize).max(33)];
    req[1] = 0x08;
    req[2] = 0x00;
    req[3] = 0x07;
    for _ in 0..2 {
        if let Some(r) = ask(h, &req, &[0x08, 0x00, 0x07], 600) {
            return ((1..=100).contains(&r[3])).then_some(r[3]);
        }
    }
    None
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let via_first = iface
        .product
        .as_deref()
        .map(|p| {
            let p = p.to_lowercase();
            p.contains("urx") || p.contains("evo80")
        })
        .unwrap_or(false);

    let cmsg = timeout_ms.max(1200);
    let level = if via_first {
        via_query(&h, iface).or_else(|| pmo_query(&h, iface))
    } else {
        pmo_query(&h, iface).or_else(|| via_query(&h, iface))
    };
    let _ = cmsg;

    let level = level.ok_or_else(|| "PMO / VIA 通道没有回报电量（键盘可能休眠或切到有线/蓝牙）".to_string())?;
    Ok(RawReading {
        percent: level,
        state: if level >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: None,
        source: "PMO Hub / VIA · FF60:0061".into(),
    })
}
