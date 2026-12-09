//! MCHOSE 现代协议（VID 3837）：FF01:0001（MCHOSE K7 V2 Ultra+ / A7 V2 等）或 FF80:0001（K87 V3）。
//!
//!   请求 输出报告 4D：[4D][01][flags 01 = 读][len 00][cmd lo][cmd hi][biz][seq][xor of bytes 2..7]
//!        cmd 0x0900 = 读设备信息（电量就在里面）
//!   回复 输入报告 4D：同样的头 + len 字节数据 + 校验（xor of bytes 2..7+len）
//!        数据 [10] = 链路（0 未连、1 线缆、2 接收器）、[11] 充电、[12] 电量%、[13] 游戏模式
//!   鼠标关机时接收器仍应答，但 len = 1 且用单个 0xFF 代替型号 id —— 此时没有电量，按"休眠"处理。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 2);
    let len = (iface.output_len as usize).max(64);
    let mut req = vec![0u8; len];
    req[0] = 0x4d;
    req[1] = 0x01;
    req[2] = 0x01; // 读
    req[3] = 0x00;
    req[4] = 0x00;
    req[5] = 0x09; // 命令 0x0900
    let xor = req[2..8].iter().fold(0u8, |a, b| a ^ b);
    req[8] = xor;
    h.write(&req).map_err(|e| format!("写入失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(700) as u64);
    while std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis().max(1) as i32;
        for resp in read_reports(&h, 6, remain.min(400)) {
            let d = match strip_rid(&resp, 0x4d) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 9 || d[1] != 0x01 || d[4] != 0x00 || d[5] != 0x09 {
                continue;
            }
            let n = d[3] as usize;
            if n <= 1 {
                return Err("MCHOSE 现代协议：接收器应答但鼠标未连接（len = 1）".into());
            }
            if d.len() < 8 + n {
                continue;
            }
            let want = d[2..8 + n].iter().fold(0u8, |a, b| a ^ b);
            if want != d[8 + n] && d.len() > 8 + n {
                continue;
            }
            if n < 14 {
                continue;
            }
            let link = d[18];
            let charging = d[19] != 0;
            let pct = d[20];
            if pct > 100 {
                continue;
            }
            if link == 0 && !charging {
                return Err("MCHOSE 现代协议：鼠标没有连上接收器".into());
            }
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
                source: format!("MCHOSE 现代 · 4D 0900（链路 {link}）"),
            });
        }
    }
    Err("MCHOSE 现代协议无有效回复".into())
}
