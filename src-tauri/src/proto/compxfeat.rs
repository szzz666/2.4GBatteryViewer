//! Compx 系特征报告（DAREU / Sharkoon / Areson / Redragon / XTRFY / Zenith / Taidu / Fantech）
//!
//! 两条常见路径，都是只读的 17 字节 08 04 查询（末字节 0x49 使总和为 0x55）：
//!   A. Feature 报告 08 发在 FF02:0002，回复 09 04 落在兄弟集合 FF01:0000：
//!      [09][04][status=0]…[6 = 电量][7 = 充电]        （DAREU EM901X / Sharkoon SGM50W / Areson）
//!   B. 输出报告 08 发在 FF02:0002，回复 08 04 同集合，整包和为 0x55：
//!      [08][04]…[6 = 电量][7 = 充电][8..9 = mV]        （DAREU A950 Wing / Zenith / Taidu）
//!
//! 另外 DAREU Togran 系（A980 Pro / EK75 Pro）用 Feature 0x0A：0A <slot<<4> <len> <class> <cmd>，
//! 回复 [1]&0x0F==2 且回显 class/cmd，[7]=1 充电、[8]=电量、[9]=满格数。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, DeviceInfo, HidInterface};

fn state_from(pct: u8, charging: bool, cable: bool) -> BatteryState {
    if charging || cable {
        BatteryState::Charging
    } else if pct >= 100 {
        BatteryState::Full
    } else {
        BatteryState::Discharging
    }
}

/// 路径 A：Feature 08（FF02:0002）→ 输入 09 04（FF01:0000）
fn compx_feature(api: &HidApi, dev: &DeviceInfo, timeout_ms: i32) -> Result<RawReading, String> {
    let feat = dev
        .interfaces
        .iter()
        .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002 && i.feature_len >= 17)
        .ok_or_else(|| "找不到 Compx Feature 集合 FF02:0002".to_string())?;
    let input = dev
        .interfaces
        .iter()
        .find(|i| i.usage_page == 0xff01 && i.input_len >= 17)
        .or_else(|| dev.interfaces.iter().find(|i| i.input_len >= 17))
        .ok_or_else(|| "找不到 Compx 输入集合 FF01:0000".to_string())?;

    let fh = open(api, &feat.path)?;
    let mut req = vec![0u8; 17];
    req[0] = 0x08;
    req[1] = 0x04;
    req[16] = 0x49;
    fh.send_feature_report(&req)
        .map_err(|e| format!("Feature 08 发送失败: {e}"))?;
    drop(fh);

    let ih = open(api, &input.path)?;
    drain(&ih, 4);
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&ih, 8, remain.min(400)) {
            if let Some(d) = strip_rid(&resp, 0x09) {
                if d.len() >= 8 && d[1] == 0x04 && d[2] == 0x00 && d[6] <= 100 {
                    return Ok(RawReading {
                        percent: d[6],
                        state: state_from(d[6], d[7] != 0, false),
                        voltage_mv: None,
                        source: "Compx · Feature 08 / 输入 09".into(),
                    });
                }
            }
        }
    }
    Err("Compx Feature 查询无回复".into())
}

/// 路径 B：输出报告 08（FF02:0002），回复 08 04 同集合，校验和 0x55
fn compx_output(api: &HidApi, dev: &DeviceInfo, timeout_ms: i32) -> Result<RawReading, String> {
    let out = dev
        .interfaces
        .iter()
        .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002 && i.output_len >= 17 && i.input_len >= 17)
        .ok_or_else(|| "找不到 Compx 双工集合 FF02:0002".to_string())?;
    let h = open(api, &out.path)?;
    drain(&h, 4);
    let mut req = vec![0u8; (out.output_len as usize).max(17)];
    req[0] = 0x08;
    req[1] = 0x04;
    req[16] = 0x49;
    h.write(&req).map_err(|e| format!("输出报告 08 发送失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(600) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 16, remain.min(400)) {
            if let Some(d) = strip_rid(&resp, 0x08) {
                if d.len() < 10 || d[1] != 0x04 || d[6] > 100 {
                    continue;
                }
                let sum: u32 = d.iter().take(17).map(|b| *b as u32).sum();
                if (sum & 0xff) as u8 != 0x55 {
                    continue;
                }
                let mv = (d[8] as u16) << 8 | d[9] as u16;
                return Ok(RawReading {
                    percent: d[6],
                    state: state_from(d[6], d[7] != 0, false),
                    voltage_mv: if (3000..=4500).contains(&mv) { Some(mv) } else { None },
                    source: "Compx · 输出 08 / 回复 08 04".into(),
                });
            }
        }
    }
    Err("Compx 输出查询无回复".into())
}

/// DAREU Togran：Feature 0x0A（65 字节，consumer-control）
fn togran(api: &HidApi, dev: &DeviceInfo, timeout_ms: i32) -> Result<RawReading, String> {
    let feat = dev
        .interfaces
        .iter()
        .find(|i| i.usage_page == 0x000c && i.usage == 1 && i.feature_len >= 65)
        .ok_or_else(|| "找不到 Togran Feature 0x0A 集合".to_string())?;
    let h = open(api, &feat.path)?;
    let mut req = vec![0u8; 65];
    req[0] = 0x0a;
    req[1] = 0x00; // slot 0：线缆，或接收器上的当前槽位
    req[2] = 4;
    req[3] = 0x07;
    req[4] = 0x80;
    h.send_feature_report(&req)
        .map_err(|e| format!("Togran Feature 发送失败: {e}"))?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(500) as u64);
    let mut buf = vec![0u8; 65];
    while std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(30));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x0a;
        if h.get_feature_report(&mut buf).is_err() || buf.len() < 11 {
            continue;
        }
        if (buf[1] & 0x0f) != 2 || buf[3] != 0x07 || buf[4] != 0x80 {
            continue;
        }
        let max_level = if buf[9] == 0 { 100u32 } else { buf[9] as u32 };
        if buf[8] as u32 > max_level {
            continue;
        }
        let pct = (buf[8] as u32 * 100 / max_level) as u8;
        return Ok(RawReading {
            percent: pct,
            state: state_from(pct, buf[7] == 1, false),
            voltage_mv: None,
            source: format!("DAREU Togran · 槽位 0 · {}/{}", buf[8], max_level),
        });
    }
    Err("DAREU Togran 查询无回复".into())
}

/// 一次性把三条路径都试一遍（哪条有回复就用哪条）。
pub fn read(api: &HidApi, dev: &DeviceInfo, timeout_ms: i32) -> Result<RawReading, String> {
    let mut errs: Vec<String> = Vec::new();
    for attempt in [compx_feature, compx_output, togran] {
        match attempt(api, dev, timeout_ms) {
            Ok(r) => return Ok(r),
            Err(e) => errs.push(e),
        }
    }
    Err(errs.join("；"))
}

/// 给 pick_iface 的兜底：优先 FF02:0002，其次 FF01:0000
pub fn pick(ifaces: &[HidInterface]) -> Option<&HidInterface> {
    ifaces
        .iter()
        .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002)
        .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff01))
        .or_else(|| ifaces.iter().find(|i| i.usage_page == 0x000c && i.feature_len >= 65))
}
