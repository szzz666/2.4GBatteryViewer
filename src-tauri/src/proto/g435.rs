//! Logitech G435（新版 046D:0ADF LIGHTSPEED 接收器）：FF00:0001 上的 64 字节无编号报告，
//! 里面是 CRC-16 帧与 "PA" 命令（不走 HID++）。
//!
//!   帧：<cmd> <body 长度> <crc lo> <crc hi> <body…>，CRC-16/XMODEM 覆盖整帧（CRC 字段先置 0）
//!   会话：84 01（打开）→ 85 01 → 80 <OTA 会话初始化> → 遥控模式读/设/读 → GET_BATTERY → 85 02（关闭）
//!   电量回复按电压：FF 帧里出现 00 07 00 06 <seq> 00 <mV lo> <mV hi>，再按 Li-Po 曲线换算
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

const CAT_OTA: u8 = 0x06;
const CAT_WIRELESS: u8 = 0x0e;
const GET_MODE: u8 = 0xe0;
const SET_MODE: u8 = 0xe1;

const SESSION_INIT: [u8; 19] = [
    0x50, 0x41, 0x06, 0x01, 0x0d, 0x00, 0x25, 0x34, 0x12, 0x5a, 0x5a, 0x01, 0x00, 0x00, 0x00, 0xf0, 0x00, 0x00,
    0x00,
];

fn crc16(data: &[u8]) -> u16 {
    let mut crc: u16 = 0;
    for b in data {
        crc ^= (*b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

fn frame(cmd: u8, body: &[u8]) -> [u8; 64] {
    let mut f = [0u8; 64];
    f[0] = cmd;
    f[1] = body.len() as u8;
    for (i, b) in body.iter().enumerate() {
        if i + 4 < f.len() {
            f[4 + i] = *b;
        }
    }
    let crc = crc16(&f);
    f[2] = (crc & 0xff) as u8;
    f[3] = (crc >> 8) as u8;
    f
}

fn pa(cat: u8, seq: u8, len: u8, payload: &[u8]) -> Vec<u8> {
    let mut v = vec![0x50, 0x41, cat, seq, len];
    v.extend_from_slice(payload);
    v
}

fn parse_mv(data: &[u8]) -> Option<u16> {
    let mut i = 0;
    while i + 8 <= data.len() {
        if data[i] == 0x00 && data[i + 1] == 0x07 && data[i + 2] == 0x00 && data[i + 3] == 0x06 && data[i + 5] == 0x00 {
            let mv = data[i + 6] as u16 | ((data[i + 7] as u16) << 8);
            if (2500..=4500).contains(&mv) {
                return Some(mv);
            }
        }
        i += 1;
    }
    None
}

fn percent_from_mv(mv: i32) -> u8 {
    const V: [i32; 16] = [4200, 4150, 4100, 4050, 4000, 3950, 3900, 3850, 3800, 3750, 3700, 3650, 3600, 3550, 3500, 3400];
    const P: [i32; 16] = [100, 95, 90, 85, 80, 75, 70, 62, 55, 45, 35, 25, 15, 10, 5, 0];
    if mv >= V[0] {
        return 100;
    }
    for i in 1..16 {
        if mv >= V[i] {
            let val = P[i] + ((P[i - 1] - P[i]) * (mv - V[i]) + (V[i - 1] - V[i]) / 2) / (V[i - 1] - V[i]);
            return val.clamp(0, 100) as u8;
        }
    }
    0
}

/// 发一帧并收集 wait_ms 内的输入报告，返回最后一批（可能带电压）
fn transact(h: &hidapi::HidDevice, cmd: u8, body: &[u8], wait_ms: i32) -> Option<u16> {
    let f = frame(cmd, body);
    let mut out = vec![0x00u8];
    out.extend_from_slice(&f);
    drain(h, 2);
    h.write(&out).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(wait_ms.max(10) as u64);
    let mut mv = None;
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 2, remain.min(wait_ms.max(10))) {
            if let Some(v) = parse_mv(&resp) {
                mv = Some(v);
            }
        }
    }
    mv
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    transact(&h, 0x84, &[0x01], 50);
    let opened = transact(&h, 0x85, &[0x01], 50).is_some() || true;
    transact(&h, 0x80, &SESSION_INIT, 450);
    let mut seq: u8 = 2;
    let mut step = |cat: u8, payload: &[u8], wait: i32| -> Option<u16> {
        let body = pa(cat, seq, payload.len() as u8, payload);
        seq = seq % 127 + 1;
        transact(&h, 0x80, &body, wait)
    };
    step(CAT_WIRELESS, &[GET_MODE], 120);
    step(CAT_WIRELESS, &[SET_MODE, 0x01], 120);
    step(CAT_WIRELESS, &[GET_MODE], 120);
    let mv = step(CAT_OTA, &[0x00, 0x31], 250);
    if opened {
        transact(&h, 0x85, &[0x02], 50);
    }
    let mv = mv.ok_or_else(|| "G435：接收器在，但耳机没回电压（关机或超出范围）".to_string())?;
    let pct = percent_from_mv(mv as i32);
    Ok(RawReading {
        percent: pct,
        state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
        voltage_mv: Some(mv),
        source: "Logitech G435 · CRC-16 / GET_BATTERY".into(),
    })
}
