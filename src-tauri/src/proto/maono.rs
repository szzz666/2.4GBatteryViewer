//! MAONO PD200W（352F:040E 接收器，interface 3，000C:0001，64 字节报告）：
//! 电池寄存器 0x0042，只用 GET（0x04）。
//!
//!   请求 C4 09 00 00 04 42 00 <校验 lo> <校验 hi>（校验 = 0x10000 - sum(bytes 0..6)）
//!   回复 [C4][长度][00][00][04]… <(寄存器, 值) 小端对> …[校验]
//!        找到寄存器 0x0042 的那一对，值（0..100）就是电量
//! 麦克风不应答时要独占设备，避免通用兜底误报 0%。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

const RID: u8 = 0xc4;
const GET: u8 = 0x04;
const REG: u16 = 0x0042;

fn checksum(data: &[u8], count: usize) -> u16 {
    let sum: u32 = data.iter().take(count).map(|b| *b as u32).sum();
    ((0x10000 - (sum & 0xffff)) & 0xffff) as u16
}

fn le16(data: &[u8], off: usize) -> Option<u16> {
    let lo = *data.get(off)? as u16;
    let hi = *data.get(off + 1)? as u16;
    Some(lo | (hi << 8))
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(64);
    let mut req = vec![0u8; len];
    req[0] = RID;
    req[1] = 9;
    req[4] = GET;
    req[5] = (REG & 0xff) as u8;
    req[6] = (REG >> 8) as u8;
    let ck = checksum(&req, 7);
    req[7] = (ck & 0xff) as u8;
    req[8] = (ck >> 8) as u8;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(1000) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(400)) {
            let d = match strip_rid(&resp, RID) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 11 || d[2] != 0 || d[3] != 0 || d[4] != GET {
                continue;
            }
            let length = d[1] as usize;
            if length < 11 || length > d.len() {
                continue;
            }
            let body_end = length - 2;
            if (body_end.saturating_sub(5)) % 4 != 0 {
                continue;
            }
            if le16(d, body_end) != Some(checksum(d, body_end)) {
                continue;
            }
            let mut off = 5;
            while off + 3 < body_end {
                if le16(d, off) == Some(REG) {
                    let value = le16(d, off + 2).unwrap_or(999);
                    if value > 100 {
                        return Err("MAONO：电量越界".into());
                    }
                    return Ok(RawReading {
                        percent: value as u8,
                        state: if value >= 100 { BatteryState::Full } else { BatteryState::Discharging },
                        voltage_mv: None,
                        source: "MAONO · 寄存器 0x0042".into(),
                    });
                }
                off += 4;
            }
        }
    }
    Err("MAONO 寄存器查询无回复（麦克风可能关机）".into())
}
