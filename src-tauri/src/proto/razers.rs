//! Razer 耳机（不是 90 字节的 Synapse 特征报告）。
//!
//! A. Avnera 通道（Barracuda X 2021 接收器 1532:0536、BlackShark V2 Pro 2020 的 1532:0528）：
//!    FF00:0001 上的 Feature 0xFF（64 字节）：先 SET [FF 0A 00 FD 04 12 F1 02 05]，
//!    再每隔 100 ms 读最多 5 次：
//!      新数据 = FF 0F 05 FE 12 04 1F 08 05，掉线 = FF 01 00 FE 12 04 1F 08 05
//!      mV = r[12]<<8|r[13]、充电 = r[11]==0x09、电量 = r[14]（充电时接收器会把电量跳到 80%，所以不采信）
//! B. 02 帧（BlackShark V2 HyperSpeed 1532:0565、V3 系 0576/0577/0579/057A/0A4E/0A55）：
//!    64 字节输出报告 02：[02][00][seq][00 00 00][04][00][00][80][cmd][00 00]…，[62] = 前 62 字节异或
//!    cmd 0x21 = 电量、0x2A = 充电；回复 value 在 r[13]
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

const AVNERA_FRESH: [u8; 9] = [0xff, 0x0f, 0x05, 0xfe, 0x12, 0x04, 0x1f, 0x08, 0x05];
const AVNERA_STALE: [u8; 9] = [0xff, 0x01, 0x00, 0xfe, 0x12, 0x04, 0x1f, 0x08, 0x05];

fn avnera(api: &HidApi, iface: &HidInterface) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let mut req = vec![0u8; 64];
    req[0] = 0xff;
    req[1] = 0x0a;
    req[2] = 0x00;
    req[3] = 0xfd;
    req[4] = 0x04;
    req[5] = 0x12;
    req[6] = 0xf1;
    req[7] = 0x02;
    req[8] = 0x05;
    h.send_feature_report(&req)
        .map_err(|e| format!("Avnera 发送失败: {e}"))?;
    let mut buf = vec![0u8; 64];
    for read in 0..5 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0xff;
        if h.get_feature_report(&mut buf).is_err() || buf.len() != 64 {
            continue;
        }
        let fresh = buf[..9] == AVNERA_FRESH;
        let offline = read == 4 && buf[..9] == AVNERA_STALE;
        if !fresh && !offline {
            continue;
        }
        if offline {
            return Err("Razer 耳机：接收器在，但耳机未连接".into());
        }
        let mv = ((buf[12] as u16) << 8) | buf[13] as u16;
        if mv == 0 {
            return Err("Razer 耳机：读到 0 mV，耳机可能关机".into());
        }
        let charging = buf[11] == 0x09;
        let pct = if charging { 0 } else { buf[14].min(100) };
        return Ok(RawReading {
            percent: pct,
            state: if charging {
                BatteryState::Charging
            } else if pct >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: Some(mv),
            source: "Razer Avnera · Feature FF".into(),
        });
    }
    Err("Razer Avnera：没有拿到新数据".into())
}

fn checksum(b: &[u8]) -> u8 {
    let mut x = 0u8;
    for v in b.iter().take(62) {
        x ^= *v;
    }
    x
}

fn hs_query(h: &hidapi::HidDevice, iface: &HidInterface, cmd: u8, seq: u8) -> Option<u8> {
    let mut req = vec![0u8; 64];
    req[0] = 0x02;
    req[2] = seq;
    req[6] = 0x04;
    req[9] = 0x80;
    req[10] = cmd;
    req[62] = checksum(&req);
    drain(h, 2);
    h.write(&req).ok()?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(650);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(h, 3, remain.min(300)) {
            if resp.len() < 64 || resp[0] != 0x02 || resp[2] != seq || resp[10] != cmd || resp[12] < 1 {
                continue;
            }
            if checksum(&resp) != resp[62] {
                continue;
            }
            return Some(resp[13]);
        }
    }
    let _ = iface;
    None
}

fn frame02(api: &HidApi, iface: &HidInterface) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let mut level = None;
    for seq in [0x60u8, 0x61, 0x62] {
        if let Some(v) = hs_query(&h, iface, 0x21, seq) {
            level = Some(v);
            break;
        }
    }
    let level = level.ok_or_else(|| "Razer 02 帧：电量查询无回复".to_string())?;
    if level > 100 {
        return Err("Razer 02 帧：电量越界".into());
    }
    let charging = hs_query(&h, iface, 0x2a, 0x60).map(|v| v == 1).unwrap_or(false);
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
        source: "Razer 耳机 · 02 帧 21/2A".into(),
    })
}

fn pa_frame(rid: u8, total_len: u8, inner_len: u8, ty: u8, cmd: u8, flag: u8) -> Vec<u8> {
    let mut b = vec![0u8; 64];
    b[0] = rid;
    b[1] = 0x80;
    b[2] = total_len;
    b[5] = b'P';
    b[6] = b'A';
    b[7] = inner_len;
    b[9] = ty;
    b[10] = cmd;
    b[11] = flag;
    b
}

fn pa_query(h: &hidapi::HidDevice, iface: &HidInterface, cmd: u8) -> Option<u8> {
    let rid = if iface.product_id == 0x053a { 0x01u8 } else { 0x02u8 };
    let len = (iface.output_len as usize).max(64);
    let mut remote = pa_frame(rid, 0x07, 0x0e, 0x02, 0xe1, 1);
    remote.resize(len, 0);
    drain(h, 2);
    let _ = h.write(&remote);
    std::thread::sleep(std::time::Duration::from_millis(35));
    let mut value = None;
    for _ in 0..3 {
        let _ = h.write(&remote);
        let mut q = pa_frame(rid, 0x08, 0x08, 0x03, cmd, 0);
        q.resize(len, 0);
        if h.write(&q).is_err() {
            break;
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_millis(150);
        while std::time::Instant::now() < deadline {
            let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
            for resp in read_reports(h, 2, remain.min(150)) {
                if resp.len() >= 16 && resp[0] == rid && resp[12] == cmd && resp[13] == 0x01 && resp[14] >= 1 {
                    value = Some(resp[15]);
                    break;
                }
            }
            if value.is_some() {
                break;
            }
        }
        if value.is_some() {
            break;
        }
    }
    let mut off = pa_frame(rid, 0x07, 0x0e, 0x02, 0xe1, 0);
    off.resize(len, 0);
    let _ = h.write(&off);
    value
}

fn pa(api: &HidApi, iface: &HidInterface) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let level = pa_query(&h, iface, 0x21).ok_or_else(|| "Razer PA：电量查询无回复".to_string())?;
    if level > 100 {
        return Err("Razer PA：电量越界".into());
    }
    let charging = pa_query(&h, iface, 0x2a).map(|v| v > 0).unwrap_or(false);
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
        source: "Razer PA · 21/2A".into(),
    })
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let mut errs: Vec<String> = Vec::new();
    if iface.feature_len >= 64 && iface.usage_page == 0xff00 {
        match avnera(api, iface) {
            Ok(r) => return Ok(r),
            Err(e) => errs.push(e),
        }
    }
    if iface.output_len >= 64 {
        match pa(api, iface) {
            Ok(r) => return Ok(r),
            Err(e) => errs.push(e),
        }
        match frame02(api, iface) {
            Ok(r) => return Ok(r),
            Err(e) => errs.push(e),
        }
    }
    Err(errs.join("；"))
}
