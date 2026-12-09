//! Sony INZONE 耳机（HCI 命令层，HID 通道）：
//!   H9 II（054C:0FA8）、H5（054C:0EBF）、INZONE Buds 接收器（054C:0EC2）走 FF04 上的报告 02（64 字节）。
//!   第一代 H9 / H7（054C:0E53）只开放串口（460800 8N1），本项目的 HID 通道读不到。
//!
//!   命令包：01 00 FC <len = 8+n> 96 C3 <addr> <event> <type> <tid lo> <tid hi> <payload n> <sum>
//!            sum = 从 96 起到底的字节和
//!   事件包：04 FF <len> 00 96 C3 <addr> <event> <type> <tid lo> <tid hi> <payload n> <sum>
//!   电量 = event 04 的 GET（addr 0x41）回复：耳机载荷 [充电][电量]，电量 0xFF 表示关机；
//!          Buds 载荷 [状态][电量] 依次是左耳、右耳、仓，0xFF 表示该只放在仓里。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

fn battery_get(tid: u16) -> Vec<u8> {
    let mut p = vec![0x01, 0x00, 0xfc, 8, 0x96, 0xc3, 0x41, 0x04, 0x01, (tid & 0xff) as u8, (tid >> 8) as u8, 0];
    let end = p.len() - 1;
    let sum: u32 = p[4..end].iter().map(|b| *b as u32).sum();
    p[end] = (sum & 0xff) as u8;
    p
}

/// 解析一个事件包，返回 (event id, type, payload)
fn parse_event(f: &[u8]) -> Option<(u8, u8, Vec<u8>)> {
    if f.len() < 12 || f[0] != 0x04 || f[1] != 0xff || f[3] != 0x00 || f[4] != 0x96 || f[5] != 0xc3 {
        return None;
    }
    if (f[6] >> 4) != 1 {
        return None;
    }
    let sum: u32 = f[3..f.len() - 1].iter().map(|b| *b as u32).sum();
    if (sum & 0xff) as u8 != f[f.len() - 1] {
        return None;
    }
    Some((f[7], f[8], f[11..f.len() - 1].to_vec()))
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let buds = iface.product_id == 0x0ec2;
    let h = open(api, &iface.path)?;
    drain(&h, 3);
    let cmd = battery_get(1);
    let mut req = vec![0u8; (iface.output_len as usize).max(64)];
    req[0] = 0x02;
    req[1] = cmd.len() as u8;
    req[2..2 + cmd.len()].copy_from_slice(&cmd);
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(700) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 4, remain.min(300)) {
            let d = match strip_rid(&resp, 0x02) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 2 {
                continue;
            }
            let packet = &d[1..];
            if let Some((id, ty, payload)) = parse_event(packet) {
                if id != 0x04 || ty != 0x10 || payload.is_empty() {
                    continue;
                }
                return decode(payload, buds);
            }
        }
    }
    Err("INZONE：没有收到电量事件（耳机可能关机，或第一代只开放串口）".into())
}

fn decode(payload: Vec<u8>, buds: bool) -> Result<RawReading, String> {
    if buds {
        // [状态][电量] × 左 / 右 / 仓
        let mut levels = Vec::new();
        let mut i = 0;
        while i + 1 < payload.len() && levels.len() < 3 {
            let pct = payload[i + 1];
            if pct != 0xff && pct <= 100 {
                levels.push(pct);
            }
            i += 2;
        }
        let pct = *levels.first().ok_or_else(|| "INZONE Buds：两只耳塞都在仓里或没有读数".to_string())?;
        return Ok(RawReading {
            percent: pct,
            state: if pct >= 100 { BatteryState::Full } else { BatteryState::Discharging },
            voltage_mv: None,
            source: format!("INZONE Buds · 左耳 {pct}%（共 {} 项）", levels.len()),
        });
    }
    let charging = payload[0] != 0;
    let pct = payload[1];
    if pct == 0xff {
        return Err("INZONE：耳机已关机".into());
    }
    if pct > 100 {
        return Err("INZONE：电量越界".into());
    }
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
        source: "INZONE · HCI 事件 04".into(),
    })
}
