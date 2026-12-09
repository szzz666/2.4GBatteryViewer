//! ASUS ROG（VID 0B05）键盘 / 鼠标电量：报告 id + 12 + 子命令。
//!
//!   查询 [rid][0x12][sub]，sub 01 = 键盘、07 = 鼠标
//!   回复 [rid][0x12][sub]…：键盘 [6] = 电量%（Falchion 系在 [11]）、[9] == 1 充电
//!                         鼠标 [5] = 档位（老式 0..4 的 ×25）、[10] != 0 充电
//!   睡眠时回复 [1..2] = FF AA
//! 下标都把 report id 算在内，所以这里统一把回复整理成「[0] = report id, [1..] = 载荷」。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, DeviceInfo};

fn is_keyboard(dev: &DeviceInfo) -> bool {
    dev.interfaces
        .iter()
        .any(|i| i.usage_page == 0x0001 && (i.usage == 0x06 || i.usage == 0x07))
}

fn query(
    api: &HidApi,
    dev: &DeviceInfo,
    sub: u8,
    rid: u8,
    timeout_ms: i32,
) -> Result<Option<Vec<u8>>, String> {
    let iface = dev
        .interfaces
        .iter()
        .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001 && i.input_len >= 12)
        .or_else(|| dev.interfaces.iter().find(|i| i.usage_page >= 0xff00 && i.input_len >= 12))
        .ok_or_else(|| "找不到 ROG 厂商 HID 集合".to_string())?;
    let h = open(api, &iface.path)?;
    drain(&h, 2);
    let mut req = vec![0u8; iface.output_len.max(3) as usize];
    req[0] = rid;
    req[1] = 0x12;
    req[2] = sub;
    if h.write(&req).is_err() {
        return Ok(None);
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(400) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 3, remain.min(400)) {
            let payload = match strip_rid(&resp, 0x12) {
                Some(d) => d,
                None => continue,
            };
            if payload.len() < 12 {
                continue;
            }
            if payload[0] == 0xff && payload[1] == 0xaa {
                return Ok(None);
            }
            if payload[0] != 0x12 || payload[1] != sub {
                continue;
            }
            // 还原「[0] = report id」的下标布局
            let mut buf = vec![rid];
            buf.extend_from_slice(payload);
            return Ok(Some(buf));
        }
    }
    Ok(None)
}

pub fn read(api: &HidApi, dev: &DeviceInfo, timeout_ms: i32) -> Result<RawReading, String> {
    let kb = is_keyboard(dev);
    let sub = if kb { 0x01 } else { 0x07 };
    // ROG Omni 接收器上各设备用不同 report id；先试无编号（0），再试集合里登记过的 id
    let mut rids: Vec<u8> = vec![0x00];
    for i in &dev.interfaces {
        for rid in &i.report_ids {
            if !rids.contains(rid) {
                rids.push(*rid);
            }
        }
    }
    rids.push(0x02);
    rids.push(0x06);
    rids.push(0x05);

    for rid in rids {
        let buf = match query(api, dev, sub, rid, timeout_ms)? {
            Some(b) => b,
            None => continue,
        };
        if buf.len() < 12 {
            continue;
        }
        if kb {
            let pct = if buf[6] <= 100 { buf[6] } else { buf[11] };
            if pct > 100 {
                continue;
            }
            return Ok(RawReading {
                percent: pct,
                state: if buf[9] == 1 {
                    BatteryState::Charging
                } else if pct >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: None,
                source: format!("ROG · 12 {sub:02X}（rid {rid:02X}）"),
            });
        }
        let level = buf[5];
        let pct = if level <= 4 { level * 25 } else { level.min(100) };
        if pct == 0 {
            return Err("ROG 鼠标回复电量为 0（不可用，多为休眠）".into());
        }
        return Ok(RawReading {
            percent: pct,
            state: if buf[10] != 0 {
                BatteryState::Charging
            } else if pct >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: None,
            source: format!("ROG · 12 {sub:02X}（rid {rid:02X}）"),
        });
    }
    Err("ROG 协议无有效回复（设备可能休眠或未配对）".into())
}
