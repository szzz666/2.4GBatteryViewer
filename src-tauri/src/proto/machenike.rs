//! Machenike L7 Arctic / L7 Mix：Feature Report 0x51 + 命令 0x06，21 字节。
//!
//! 回复：51 06 … 8A 24 4E FF … [10] 链路位、[11] 电量、[12] 充电。
//! 线缆连接时 [10]&7 为 0，接收器为 1。
use hidapi::HidApi;

use super::{open, RawReading};
use crate::model::{BatteryState, HidInterface};

const LEN: usize = 21;

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let cable = iface.interface_number == 2;
    let h = open(api, &iface.path)?;
    let mut req = vec![0u8; LEN];
    req[0] = 0x51;
    req[1] = 0x06;
    h.send_feature_report(&req)
        .map_err(|e| format!("发送 Feature 0x51 失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(200) as u64);
    let mut buf = vec![0u8; LEN];
    while std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(10));
        buf.iter_mut().for_each(|b| *b = 0);
        buf[0] = 0x51;
        if h.get_feature_report(&mut buf).is_err() {
            continue;
        }
        if buf[0] != 0x51 || buf[1] != 0x06 || buf[4] != 0x8a || buf[5] != 0x24 || buf[6] != 0x4e || buf[7] != 0xff {
            continue;
        }
        if (buf[10] & 7) != (if cable { 0 } else { 1 }) {
            continue;
        }
        let connected = cable || (buf[10] & 8) != 0;
        if connected && (buf[11] > 100 || buf[12] > 1) {
            continue;
        }
        if !connected {
            return Err("Machenike：接收器在，但鼠标未连接（休眠或关机）".into());
        }
        return Ok(RawReading {
            percent: buf[11],
            state: if buf[12] == 1 {
                BatteryState::Charging
            } else if buf[11] >= 100 {
                BatteryState::Full
            } else {
                BatteryState::Discharging
            },
            voltage_mv: None,
            source: format!("Machenike · Feature 0x51（{}）", if cable { "线缆" } else { "接收器" }),
        });
    }
    Err("Machenike 协议无有效回复".into())
}
