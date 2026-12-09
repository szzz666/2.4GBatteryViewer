//! DARKRIM SHADOW（3654:6901 接收器）：带 CRC-16 的 TLV 查询。
//!
//! 请求 FE <seq> 10 00 01 00 01 02 00 01 00 <crc hi> <crc lo>，放在 report id 0 前面
//! 回复同样带 CRC；TLV 类型 01 的 1 个字节就是电量：bit7 = 充电、bit0..6 = 电量%。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn crc16(data: &[u8], count: usize) -> u16 {
    let mut crc: u16 = 0xffff;
    for i in 0..count.min(data.len()) {
        crc ^= (data[i] as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 { (crc << 1) ^ 0x1021 } else { crc << 1 };
        }
    }
    crc
}

static SEQ: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

fn request(seq: u8, len: usize) -> Vec<u8> {
    let mut body = vec![0xfeu8, seq, 0x10, 0, 1, 0, 1, 2, 0, 1, 0];
    let crc = crc16(&body, body.len());
    body.push((crc >> 8) as u8);
    body.push((crc & 0xff) as u8);
    let mut out = vec![0u8; len.max(body.len() + 1)];
    out[0] = 0x00;
    out[1..1 + body.len()].copy_from_slice(&body);
    out
}

fn parse(resp: &[u8], seq: u8) -> Option<(u8, bool)> {
    let d = strip_rid(resp, 0xfe)?;
    if d.len() < 11 || d[1] != seq || d[2] != 0x10 || d[3] != 0 || d[4] != 2 || d[5] != 0 || d[6] > 1 {
        return None;
    }
    let len = d[7] as usize | ((d[8] as usize) << 8);
    if len > 53 || len + 11 > d.len() {
        return None;
    }
    let end = 9 + len;
    let want = ((d[end] as u16) << 8) | d[end + 1] as u16;
    if crc16(d, end) != want {
        return None;
    }
    let mut i = 9;
    let mut value: Option<u8> = None;
    while i < end {
        if end - i < 2 {
            return None;
        }
        let ty = d[i];
        let size = d[i + 1] as usize;
        i += 2;
        if size > end - i {
            return None;
        }
        if ty == 1 {
            if size != 1 || value.is_some() || (d[i] & 0x7f) > 100 {
                return None;
            }
            value = Some(d[i]);
        }
        i += size;
    }
    let v = value?;
    Some((v & 0x7f, v & 0x80 != 0))
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 15 + 1;
    let req = request(seq, iface.output_len as usize);
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(800) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(500)) {
            if let Some((pct, charging)) = parse(&resp, seq) {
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
                    source: "DARKRIM · FE 10 TLV".into(),
                });
            }
        }
    }
    Err("DARKRIM 接收器无有效回复".into())
}
