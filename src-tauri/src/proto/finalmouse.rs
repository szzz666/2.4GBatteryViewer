//! Finalmouse UltralightX / Starlight X（VID 361D）：xpanel 的帧格式。
//!
//!   [report id][内部长度 = 2 + n][0x80 | 命令][n][n 个载荷字节]
//!   空载荷的写就是 GET；回复是普通命令的输入报告
//!   ULX 接收器 0100：输出报告 04、回复输入 05；SLX 0300 / 0301：输出 01、回复 02
//! 先发 xpanel 的第一个读（ULX 21 / SLX 57），再发 wake/all（96）让接收器推状态：
//!   5 = 电压 mV（u16 LE）、38 = [电量][mV]、37 = 充电、36 = 链路
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

const K_VOLTAGE: u8 = 5;
const K_LINK: u8 = 36;
const K_CHARGING: u8 = 37;
const K_SOC: u8 = 38;
const K_WAKE: u8 = 96;

fn percent_from_mv(mv: i32) -> u8 {
    const MV: [i32; 7] = [3000, 3620, 3660, 3740, 3880, 4170, 4380];
    const PCT: [f64; 7] = [0.2, 5.0, 10.0, 25.0, 50.0, 75.0, 100.0];
    if mv <= MV[0] {
        return 0;
    }
    for i in 1..MV.len() {
        if mv > MV[i] {
            continue;
        }
        let f = (mv - MV[i - 1]) as f64 / (MV[i] - MV[i - 1]) as f64;
        let v = PCT[i - 1] + (PCT[i] - PCT[i - 1]) * f + 0.5;
        return v.floor().min(100.0) as u8;
    }
    100
}

struct Status {
    soc: Option<u8>,
    mv: i32,
    charging: Option<i32>,
    link: Option<i32>,
}

fn decode(r: &[u8], in_id: u8, st: &mut Status) {
    if r.len() < 4 || r[0] != in_id {
        return;
    }
    let inner = (r[1] as usize).min(r.len() - 2);
    if inner < 2 {
        return;
    }
    let n = (r[3] as usize).min(inner - 2);
    let p = &r[4..];
    match r[2] {
        K_VOLTAGE => {
            if n >= 2 {
                let mv = p[0] as i32 | ((p[1] as i32) << 8);
                if mv > 0 && mv < 5000 {
                    st.mv = mv;
                }
            }
        }
        K_SOC => {
            if n >= 3 && p[0] <= 100 {
                st.soc = Some(p[0]);
                let mv = p[1] as i32 | ((p[2] as i32) << 8);
                if mv > 0 && mv < 5000 {
                    st.mv = mv;
                }
            }
        }
        K_CHARGING => {
            if n >= 1 {
                st.charging = Some(p[0] as i32);
            }
        }
        K_LINK => {
            if n >= 1 {
                st.link = Some(p[0] as i32);
            }
        }
        _ => {}
    }
}

pub fn read(api: &HidApi, iface: &HidInterface, timeout_ms: i32) -> Result<RawReading, String> {
    let (out_id, in_id, first) = match iface.product_id {
        0x0100 => (0x04u8, 0x05u8, 21u8),
        0x0300 | 0x0301 => (0x01, 0x02, 57),
        _ => return Err("Finalmouse：未知的接收器 id".into()),
    };
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let len = (iface.output_len as usize).max(5);
    let send = |cmd: u8| {
        let mut req = vec![0u8; len];
        req[0] = out_id;
        req[1] = 2;
        req[2] = 0x80 | cmd;
        req[3] = 0;
        let _ = h.write(&req);
    };
    send(first);
    send(K_WAKE);
    send(K_SOC);

    let mut st = Status { soc: None, mv: 0, charging: None, link: None };
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(900) as u64);
    while std::time::Instant::now() < deadline {
        for resp in read_reports(&h, 4, 200) {
            decode(&resp, in_id, &mut st);
        }
        if let Some(soc) = st.soc {
            return Ok(mk(soc, st));
        }
        if st.mv > 0 {
            let soc = percent_from_mv(st.mv);
            return Ok(mk(soc, st));
        }
    }
    Err("Finalmouse：没有收到状态帧（鼠标可能关机）".into())
}

fn mk(soc: u8, st: Status) -> RawReading {
    let charging = st.charging.unwrap_or(0) == 1;
    RawReading {
        percent: soc,
        state: if charging {
            BatteryState::Charging
        } else if soc >= 100 {
            BatteryState::Full
        } else {
            BatteryState::Discharging
        },
        voltage_mv: None,
        source: format!(
            "Finalmouse · 状态帧（{} mV{}）",
            st.mv,
            match st.link {
                Some(0) => " · 未连接",
                _ => "",
            }
        ),
    }
}
