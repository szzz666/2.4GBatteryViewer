//! 内置设备库：把上游 BatteryHub（krisgfx9/Wireless-Device-Battery-Monitor）
//! 「Supported devices」表里的全部型号 / VID:PID 固化进来，用于
//!   * 识别型号（面板直接显示品牌 + 型号，而不是 "USB Receiver"）
//!   * 决定优先尝试哪个协议族
//! 数据表在 registry_data.rs，这里只放类型与查询逻辑。
pub mod data;

pub use data::MODELS;

/// 一条设备型号记录。
pub struct Model {
    pub brand: &'static str,
    /// 型号描述（同一接收器共用多个型号时写成 "A / B / C"）
    pub model: &'static str,
    /// mouse / keyboard / combo / headset / earbuds / controller / receiver / other
    pub kind: &'static str,
    /// 首选协议族 id（空 = 只做通用探测）
    pub proto: &'static str,
    /// 备注：连接方式、需要什么固件、是否未实现读取
    pub note: &'static str,
    /// (VID, PID)。PID = 0xFFFF 表示该 VID 下所有型号
    pub ids: &'static [(u16, u16)],
}

impl Model {
    /// 展示用短型号：取第一个 "/" 前的型号，去掉括号注释。
    pub fn short(&self) -> String {
        let first = self.model.split(" / ").next().unwrap_or(self.model);
        let trimmed = match first.find('（') {
            Some(i) => &first[..i],
            None => first,
        }
        .trim();
        if trimmed.is_empty() {
            self.brand.to_string()
        } else {
            format!("{} {}", self.brand, trimmed)
        }
    }

    pub fn display(&self) -> String {
        if self.model.is_empty() {
            self.brand.to_string()
        } else {
            format!("{} {}", self.brand, self.model)
        }
    }
}

/// 精确查，查不到再查该 VID 的通配记录。
pub fn lookup(vid: u16, pid: u16) -> Option<&'static Model> {
    let mut wild = None;
    for m in MODELS {
        for &(v, p) in m.ids {
            if v != vid {
                continue;
            }
            if p == pid {
                return Some(m);
            }
            if p == 0xFFFF && wild.is_none() {
                wild = Some(m);
            }
        }
    }
    wild
}

/// 展示用名称，例如 "AULA SC580 / SC580X"。
pub fn display(vid: u16, pid: u16) -> Option<String> {
    lookup(vid, pid).map(|m| m.display())
}

/// 设备类别提示（识别不到时返回 None）。
pub fn kind(vid: u16, pid: u16) -> Option<&'static str> {
    lookup(vid, pid).map(|m| m.kind)
}

/// 首选协议族（空字符串表示没有专属协议）。
pub fn proto(vid: u16, pid: u16) -> Option<&'static str> {
    lookup(vid, pid)
        .map(|m| m.proto)
        .filter(|p| !p.is_empty())
}

/// 库里登记了多少个型号 / 多少个 VID:PID。
pub fn stats() -> (usize, usize) {
    let ids = MODELS.iter().map(|m| m.ids.len()).sum();
    (MODELS.len(), ids)
}
