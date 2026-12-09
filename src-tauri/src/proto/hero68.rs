//! AULA HERO 68 Air（372E:106C「8K Wireless Receiver」）的 HERO 链路层：
//! 20 字节帧 09 66 …，4 个数据帧 + 1 个 trailer，每帧等键盘 ACK（150 ms 未 ACK 就重发）。
//!
//!   头：[09][66][05|counter&4<<7][index|counter&2<<7][type|counter&1<<7]
//!   type：0x0E = 数据、0x08 = 主机 trailer、0x07 = 设备 trailer、0x00 = ACK
//!   数据帧：载荷从消息的 (index-1)*14 起取 14 字节，[19] = 第 1..18 字节和
//!   电量请求消息：56 字节，[0]=09、[1]=0x87（读电量）、[4]=01
//!   回复：键盘的首个数据帧 [5]==0x87 时 [11] = 电量、[12] 的 bit4 = 充电；
//!        键盘自己推的 [5]==0xFE && [6]==0x05 里 [7] = 电量、[8] = 标志
use hidapi::HidApi;

use super::{drain, open, read_reports, RawReading};
use crate::model::{BatteryState, HidInterface};

const ID: u8 = 0x09;
const MAGIC: u8 = 0x66;
const T_DATA: u8 = 0x0e;
const T_ACK: u8 = 0x00;
const T_TRAILER_HOST: u8 = 0x08;
const T_TRAILER_DEV: u8 = 0x07;
const DEADLINE_MS: i32 = 1000;
const RESEND_MS: u128 = 150;

fn sum_range(b: &[u8], from: usize, to: usize) -> u8 {
    let mut s: u32 = 0;
    for v in b.iter().take(to).skip(from) {
        s += *v as u32;
    }
    (s & 0xff) as u8
}

fn header(counter: i32, index: u8, ty: u8) -> [u8; 20] {
    let mut f = [0u8; 20];
    f[0] = ID;
    f[1] = MAGIC;
    f[2] = 0x05 | if counter & 4 != 0 { 0x80 } else { 0 };
    f[3] = index | if counter & 2 != 0 { 0x80 } else { 0 };
    f[4] = ty | if counter & 1 != 0 { 0x80 } else { 0 };
    f
}

fn data_frame(counter: i32, index: u8, msg: &[u8]) -> [u8; 20] {
    let mut f = header(counter, index, T_DATA);
    let base = (index as usize - 1) * 14;
    for i in 0..14 {
        f[5 + i] = *msg.get(base + i).unwrap_or(&0);
    }
    f[19] = sum_range(&f, 1, 19);
    f
}

fn trailer(counter: i32, msg: &[u8]) -> [u8; 20] {
    let mut f = header(counter, 5, T_TRAILER_HOST);
    f[12] = 0xffu8.wrapping_sub(sum_range(msg, 0, msg.len()));
    f[13] = sum_range(&f, 1, 13);
    f
}

fn ack_for(r: &[u8]) -> [u8; 20] {
    let mut f = [0u8; 20];
    f[0] = ID;
    f[1] = MAGIC;
    f[2] = r[2];
    f[3] = r[3];
    f[4] = r[4] & 0x80;
    f[5] = sum_range(&f, 1, 5);
    f
}

fn is_ack_for(r: &[u8], f: &[u8; 20]) -> bool {
    (r[4] & 0x7f) == T_ACK
        && r[2] == f[2]
        && r[3] == f[3]
        && (r[4] & 0x80) == (f[4] & 0x80)
        && r[5] == sum_range(r, 1, 5)
}

struct Hero<'a> {
    h: &'a hidapi::HidDevice,
    end: std::time::Instant,
    level: Option<u8>,
    flags: Option<u8>,
    in_reply: bool,
    reply_done: bool,
}

impl<'a> Hero<'a> {
    fn remaining(&self) -> i32 {
        let left = self.end.saturating_duration_since(std::time::Instant::now());
        left.as_millis() as i32
    }

    /// 读一帧（顺带应答键盘的数据帧 / trailer，并在首个数据帧里取电量）
    fn read_frame(&mut self, wait_ms: i32) -> Option<Vec<u8>> {
        if wait_ms <= 0 {
            return None;
        }
        for resp in read_reports(self.h, 1, wait_ms) {
            if resp.len() < 20 || resp[0] != ID || resp[1] != MAGIC {
                continue;
            }
            let ty = resp[4] & 0x7f;
            if ty == T_DATA {
                if resp[19] != sum_range(&resp, 1, 19) {
                    continue; // 校验错：不应答，让键盘重发
                }
                let ack = ack_for(&resp);
                let _ = self.h.write(&ack);
                if resp[3] & 0x7f == 1 {
                    self.inspect(&resp);
                }
                return Some(resp);
            }
            if ty == T_TRAILER_DEV {
                let ack = ack_for(&resp);
                let _ = self.h.write(&ack);
                if self.in_reply {
                    self.reply_done = true;
                }
                self.in_reply = false;
                return Some(resp);
            }
            return Some(resp);
        }
        None
    }

    fn inspect(&mut self, r: &[u8]) {
        self.in_reply = false;
        if r[5] == 0x87 && (1..=100).contains(&r[11]) {
            self.level = Some(r[11]);
            self.flags = Some(r[12]);
            self.in_reply = true;
        } else if r[5] == 0xfe && r[6] == 0x05 && (1..=100).contains(&r[7]) && self.level.is_none() {
            self.level = Some(r[7]);
            self.flags = Some(r[8]);
        }
    }

    fn send_frame(&mut self, f: &[u8; 20]) -> bool {
        while self.remaining() > 0 {
            if self.h.write(f).is_err() {
                return false;
            }
            let resend_at = std::time::Instant::now() + std::time::Duration::from_millis(RESEND_MS as u64);
            loop {
                let wait = resend_at.saturating_duration_since(std::time::Instant::now());
                let wait_ms = (wait.as_millis() as i32).min(self.remaining());
                if wait_ms <= 0 {
                    break;
                }
                match self.read_frame(wait_ms) {
                    Some(r) => {
                        if r.len() >= 20 && is_ack_for(&r, f) {
                            return true;
                        }
                    }
                    None => break,
                }
            }
        }
        false
    }

    fn send_message(&mut self, msg: &[u8]) -> bool {
        let mut counter = 1;
        for index in 1u8..=4 {
            if !self.send_frame(&data_frame(counter, index, msg)) {
                return false;
            }
            counter = (counter + 1) & 7;
        }
        let tr = trailer(counter, msg);
        self.send_frame(&tr)
    }
}

pub fn read(api: &HidApi, iface: &HidInterface, _timeout_ms: i32) -> Result<RawReading, String> {
    let h = open(api, &iface.path)?;
    drain(&h, 4);
    let mut link = Hero {
        h: &h,
        end: std::time::Instant::now() + std::time::Duration::from_millis(DEADLINE_MS as u64),
        level: None,
        flags: None,
        in_reply: false,
        reply_done: false,
    };
    let mut msg = vec![0u8; 56];
    msg[0] = 0x09;
    msg[1] = 0x87;
    msg[4] = 0x01;
    let sent = link.send_message(&msg);
    // 无论发帧是否全部 ACK，都继续等到电量回复
    while link.remaining() > 0 && !(link.level.is_some() && link.reply_done) {
        if link.read_frame(link.remaining()).is_none() && !sent {
            break;
        }
    }
    let level = link.level.ok_or_else(|| "HERO 68：没有拿到电量（键盘休眠或未配对）".to_string())?;
    let charging = link.flags.map(|f| f & 0x10 != 0).unwrap_or(false);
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
        source: "HERO 68 · 09 66 链路".into(),
    })
}
