//! Royal Kludge MG6 Pro（2E3C）：QiWang 协议的只读电量查询。
//!
//! 输出报告 0：00 01 01 02 01（报告 ID 0 + 4 字节载荷）
//! 回复：00 01 01 02 <access_res> …，[4..5] 电压 mV（小端）、[6..7] 电量、[10] 是否插线
//! access_res（回复 [3] 的高 4 位）为 0 表示"接收器应答了、鼠标没应答"（休眠/关机）。
use hidapi::HidApi;

use super::{drain, open, read_reports, strip_rid, RawReading};
use crate::model::{BatteryState, HidInterface};

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    let cable = iface.usage_page == 0xfff2;
    for _ in 0..3 {
        drain(&h, 2);
        let mut req = vec![0u8; iface.output_len.max(5) as usize];
        req[0] = 0x00;
        req[1] = 0x01;
        req[2] = 0x01;
        req[3] = 0x02;
        req[4] = 0x01;
        if h.write(&req).is_err() {
            break;
        }
        for resp in read_reports(&h, 6, 150.min(timeout_ms.max(100))) {
            let d = match strip_rid(&resp, 0x01) {
                Some(d) => d,
                None => continue,
            };
            if d.len() < 11 || (d[1] & 0x0f) != 0x01 || d[2] != 0x02 {
                continue;
            }
            if ((d[3] >> 4) & 1) == 0 {
                return Err("RK 接收器应答了，但鼠标未连接（休眠或关机）".into());
            }
            let percent = d[6] as u16 | ((d[7] as u16) << 8);
            if percent > 100 {
                return Err("RK 回复电量越界".into());
            }
            let mv = d[4] as u16 | ((d[5] as u16) << 8);
            let plugged = d[10] != 0;
            return Ok(RawReading {
                percent: percent as u8,
                state: if cable || plugged {
                    BatteryState::Charging
                } else if percent >= 100 {
                    BatteryState::Full
                } else {
                    BatteryState::Discharging
                },
                voltage_mv: if (3000..=4500).contains(&mv) { Some(mv) } else { None },
                source: "QiWang · 01 01 02 01".into(),
            });
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Err("RK MG6 Pro 协议无有效回复".into())
}
