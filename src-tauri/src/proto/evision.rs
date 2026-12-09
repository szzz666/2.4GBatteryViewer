//! Evision 2.4G 接收器（320F）：Redragon K1NG M999 / AJAZZ AK992 / ATK V75X 系键盘同族。
//!
//! 输出报告 0x04：04 <seq lo> <seq hi> 1A 02 00 …
//! 回复 0x04：04 <seq> 1A 02 00 00 00 <电量> <状态>（状态 1/2 = 充电）
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

static SEQ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let seq = (SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % 0xffff + 1) as u16;
    let lo = (seq & 0xff) as u8;
    let hi = (seq >> 8) as u8;

    let h = open(api, &iface.path)?;
    drain(&h, 4);
    // 鼠标用 0x02（Redragon/AJAZZ），键盘用 0x00 或 0x06（ATK V75X / VGN / VXE），逐个试
    let ids = [0x02u8, 0x00, 0x06];
    for tag in ids {
        let mut req = vec![0u8; iface.output_len.max(32) as usize];
        req[0] = 0x04;
        req[1] = lo;
        req[2] = hi;
        req[3] = 0x1a;
        req[4] = tag;
        h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
        if let Some(r) = scan(&h, lo, hi, timeout_ms) {
            return Ok(r);
        }
    }
    Err("Evision 协议无有效回复（键盘/鼠标可能休眠）".into())
}

fn scan(h: &hidapi::HidDevice, lo: u8, hi: u8, timeout_ms: i32) -> Option<RawReading> {

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 4, remain.min(400)) {
            let d = match strip_rid(&resp, 0x04) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 10 || d[1] != lo || d[2] != hi || d[3] != 0x1a || d[5] != 0 || d[6] != 0 {
                continue;
            }
            let percent = d[8];
            let state_byte = d[9];
            if percent > 100 || state_byte > 2 {
                continue;
            }
            return Some(RawReading {
                percent,
                state: if state_byte == 1 || state_byte == 2 {
                    BatteryState::Charging
                } else if percent >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: "Evision · 04 / 1A 02".into(),
            });
        }
    }
    None
}
