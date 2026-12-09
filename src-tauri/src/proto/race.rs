//! Airoha RACE 通用电量查询（0x0CD6 属性）——Audeze Maxwell、ENDORFY Viro/LIV、
//! Alienware AW920H、Skullcandy PLYR 等采用 Airoha 2.4G 接收器的耳机都走这一套。
//!
//! 请求（输出报告 06，62 字节）：06 07 80 05 5A 03 00 D6 0C 00
//!   [06] 报告 id、[07] 帧长、[80] 收件人 = 接收器后面的耳机、
//!   之后是 RACE 帧 05 5A <u16 长度 = 3> <u16 操作码 0x0CD6> <角色 00>
//! 回复（输入报告 07，用 HidD_GetInputReport 取）：[07][长度][收件人] 后跟 RACE 帧
//!   05 <type> <u16 长度> <u16 操作码> <载荷>；电量是 0x5D 指示、操作码 0x0CD6，载荷 [状态][角色][%]
//! 没有充电位：线缆连着的 Maxwell 一定在充电，所以线缆读到就按充电显示。
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::hidwin;
use crate::model::{BatteryState, HidInterface};

const OUT_ID: u8 = 0x06;
const IN_ID: u8 = 0x07;
const RACE_IND: u8 = 0x5d;
const OP_BATTERY: u16 = 0x0cd6;

fn parse_race(data: &[u8]) -> Option<u8> {
    let mut i = 0;
    while i + 6 <= data.len() {
        if data[i] != 0x05 {
            i += 1;
            continue;
        }
        let len = data[i + 2] as usize | ((data[i + 3] as usize) << 8);
        let op = data[i + 4] as u16 | ((data[i + 5] as u16) << 8);
        if len == 0 || i + 6 + len > data.len() {
            i += 1;
            continue;
        }
        if data[i + 1] == RACE_IND && op == OP_BATTERY && len >= 3 {
            let pct = data[i + 8];
            if pct <= 100 {
                return Some(pct);
            }
        }
        i += 6 + len;
    }
    None
}

fn is_cable(iface: &HidInterface) -> bool {
    // 线缆与接收器都是 FF13:0001 62 字节；用产品名里的 "Dongle" 以外都当线缆/直连
    iface
        .product
        .as_deref()
        .map(|p| !p.to_lowercase().contains("dongle"))
        .unwrap_or(false)
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(10);
    let mut req = vec![0u8; len];
    req[0] = OUT_ID;
    req[1] = 0x07;
    req[2] = 0x80;
    req[3] = 0x05;
    req[4] = 0x5a;
    req[5] = 0x03;
    req[6] = 0x00;
    req[7] = 0xd6;
    req[8] = 0x0c;
    req[9] = 0x00;
    h.write(&req).map_err(|e| format!("RACE 查询写入失败: {e}"))?;

    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(900) as u64);
    let mut rounds = 0;
    while std::time::Instant::now() < deadline && rounds < 10 {
        rounds += 1;
        // 先试中断上报，再补一次 GetInputReport（很多 Airoha 接收器只认后者）
        for resp in read_reports(&h, 1, 60) {
            if resp.first() == Some(&IN_ID) || resp.first() == Some(&0x00) {
                if let Some(pct) = parse_race(&resp) {
                    return Ok(mk(pct, iface));
                }
            }
        }
        let n = iface.input_len.max(62) as usize;
        if let Some(data) = hidwin::poll_input_report(&iface.path, IN_ID, n) {
            if let Some(pct) = parse_race(&data) {
                return Ok(mk(pct, iface));
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    Err("Airoha RACE 查询无有效回复（耳机可能未连接或已关机）".into())
}

fn mk(pct: u8, iface: &HidInterface) -> RawReading {
    let cable = is_cable(iface);
    RawReading {
        percent: pct,
        state: if cable {
            BatteryState::Charging
        } else if pct >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: format!("Airoha RACE · 0x0CD6（{}）", if cable { "线缆/直连" } else { "2.4G 接收器" }),
    }
}
