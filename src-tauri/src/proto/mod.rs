//! 协议引擎：把各种厂商私有/公开的 HID 电量协议统一成 Reading。
pub mod astro;
pub mod akko;
pub mod aula;
pub mod beiying;
pub mod beitong;
pub mod bitdo;
pub mod cm;
pub mod cmice;
pub mod compxfeat;
pub mod crociris;
pub mod darkrim;
pub mod darmoshark;
pub mod dexp;
pub mod drivercore;
pub mod endgame;
pub mod evision;
pub mod finalmouse;
pub mod flydigi;
pub mod fractal;
pub mod g435;
pub mod g735;
pub mod gamesir;
pub mod generic;
pub mod gn;
pub mod hero68;
pub mod hidpp;
pub mod incott;
pub mod inzone;
pub mod jbl;
pub mod keychron;
pub mod machenike;
pub mod maono;
pub mod mcha5;
pub mod mcl7u;
pub mod mcg3;
pub mod mhkb;
pub mod mhmodern;
pub mod msi;
pub mod nordic;
pub mod nuphy;
pub mod niceboy;
pub mod nzxt;
pub mod pmo;
pub mod pressplay;
pub mod ps;
pub mod pslink;
pub mod race;
pub mod rapoo;
pub mod rawm;
pub mod razers;
pub mod vaxee;
pub mod rog;
pub mod razer;
pub mod registry;
pub mod rkmg;
pub mod roccat;
pub mod royuan;
pub mod sapjoy;
pub mod scyrox;
pub mod semico;
pub mod solakaka;
pub mod sonix;
pub mod sprime;
pub mod steamctl;
pub mod steelseries;
pub mod switchpro;
pub mod turtlebeach;
pub mod wobkey;
pub mod xenta;
pub mod zebronics;
pub mod zowie;

use crate::model::{BatteryState, DeviceInfo, HidInterface, Reading, ProtocolTry};
use crate::model::HidInterface as Iface;

/// 一个可打开的 HID collection。
pub struct Port {
    pub api: *const hidapi::HidApi,
    pub path: String,
    pub iface: Iface,
}

#[derive(Debug, Clone)]
pub struct RawReading {
    pub percent: u8,
    pub state: BatteryState,
    pub voltage_mv: Option<u16>,
    pub source: String,
}

impl RawReading {
    pub fn into_reading(self, key: &str, protocol: &str, latency_ms: u32, note: Option<String>) -> Reading {
        Reading {
            key: key.to_string(),
            percent: Some(self.percent.min(100)),
            state: self.state,
            voltage_mv: self.voltage_mv,
            source: self.source,
            protocol: protocol.to_string(),
            note,
            updated_at: now_ms(),
            latency_ms,
        }
    }
}

pub fn now_ms() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// 协议描述，用于 UI 展示与手动标定。
pub struct ProtocolMeta {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const PROTOCOLS: &[ProtocolMeta] = &[
    ProtocolMeta { id: "hidpp2", name: "Logitech HID++ 2.0", description: "0x1004 统一电量 / 0x1000 / 0x1001 / 0x1F20" },
    ProtocolMeta { id: "hidpp1", name: "Logitech HID++ 1.0", description: "寄存器 0x0D 百分比 / 0x07 档位" },
    ProtocolMeta { id: "razer", name: "Razer Synapse", description: "90 字节 Feature，命令类 0x07" },
    ProtocolMeta { id: "nordic52", name: "Nordic 52840 / Compx", description: "17 字节 Report 0x08，校验和 0x55（ATK/VXE/VGN/Zaopin/Pulsar…）" },
    ProtocolMeta { id: "nordic54", name: "Nordic 54L15", description: "64 字节 Report 0x08，命令 0x72（ATK Zero）" },
    ProtocolMeta { id: "aula", name: "AULA 鼠标 0x55/0xAA", description: "64 字节帧，CMD 0x30 读电量（狼蛛网页驱动）" },
    ProtocolMeta { id: "aulakb", name: "AULA 键盘/耳机", description: "Report 0x55 / Cmd 0x65，回包 55 65 电量 状态" },
    ProtocolMeta { id: "cm55", name: "C-Media 0x55/0x65", description: "通用 55 65 01 查询，回复 55 65 电量 充电" },
    ProtocolMeta { id: "mchose", name: "MCHOSE 0x55/0x65", description: "64 字节 Report 0x55，UsagePage 0xFF90" },
    ProtocolMeta { id: "realtek", name: "Realtek 推送式", description: "Report 0x13 子类型 0x1D，字节异或 0xFF" },
    ProtocolMeta { id: "steelseries", name: "SteelSeries Arctis", description: "06 18 / 00 B0 / 06 B0" },
    ProtocolMeta { id: "hyperx", name: "HyperX Cloud", description: "06 FF BB 02 查询" },
    ProtocolMeta { id: "corsair", name: "Corsair", description: "00 02 … 02 0F 查询" },
    ProtocolMeta { id: "glorious", name: "Glorious / Lamzu", description: "65 字节 Feature 00 00 00 02 02 00 83" },
    ProtocolMeta { id: "a4tech", name: "A4Tech Bloody", description: "00 80 00 … 7F" },
    ProtocolMeta { id: "hidusage", name: "标准 HID 电量", description: "Usage 0x06:0x20 Battery Strength / 0x85 电池系统" },
    ProtocolMeta { id: "winbattery", name: "Windows 电池类", description: "HidBatt 设备节点 IOCTL_BATTERY_QUERY_INFORMATION" },
    ProtocolMeta { id: "nuphy", name: "NuPhyIO", description: "55 05 21 查询，AA 05 回复（NuPhy WH80）" },
    ProtocolMeta { id: "xenta", name: "Xenta 2.4G 接收器", description: "被动帧 03 xx 40/41 状态 电量（Inphic/Delux/Attack Shark…）" },
    ProtocolMeta { id: "machenike", name: "Machenike L7", description: "Feature 0x51 + 命令 0x06，21 字节状态" },
    ProtocolMeta { id: "rkmg", name: "QiWang（RK MG6 Pro）", description: "输出报告 00 01 01 02 01，回复带电压与电量" },
    ProtocolMeta { id: "roccat", name: "ROCCAT Swarm", description: "8A 07 06 01，电压按实测放电曲线换算" },
    ProtocolMeta { id: "msi", name: "MSI Center", description: "0F 20 查询；GM41 用 A0 07 被动帧" },
    ProtocolMeta { id: "evision", name: "Evision 0x04", description: "04 seq seq 1A 02 查询（Redragon / AJAZZ）" },
    ProtocolMeta { id: "sonix", name: "SONiX 键盘接收器", description: "FF60:0061 上的 20 01 查询；0C45 系用 10 18 设备信息" },
    ProtocolMeta { id: "compxfeat", name: "Compx 特征报告", description: "08 04 查询：Feature→09 04，或输出→08 04；DAREU 另有 Togran 0A 帧" },
    ProtocolMeta { id: "pmo", name: "PMO Hub / VIA 通道", description: "36B0 接收器 FF60:0061 上的 AA 10/30/11 会话，或 VIA 08 00 07" },
    ProtocolMeta { id: "beiying", name: "BeiYing（EWEADN / RK M3）", description: "Feature Report 3：4F 81 读电量，47 00 查在线" },
    ProtocolMeta { id: "rog", name: "ASUS ROG", description: "报告 id + 12 + 子命令（01 键盘 / 07 鼠标）" },
    ProtocolMeta { id: "rapoo", name: "Rapoo VT 推送", description: "FF00:0002 上的 report 07 或老固件 BB B0" },
    ProtocolMeta { id: "race", name: "Airoha RACE", description: "RACE 0x0CD6 电量属性（Audeze / ENDORFY / Alienware / Skullcandy）" },
    ProtocolMeta { id: "nzxt", name: "NZXT", description: "FFCA:0001 上 4E 02 81 B0 遥测" },
    ProtocolMeta { id: "darkrim", name: "DARKRIM", description: "FE 帧 + TLV，CRC-16 校验" },
    ProtocolMeta { id: "crociris", name: "CROCIRIS", description: "AA 12 设备状态查询，55 12 回复" },
    ProtocolMeta { id: "jbl", name: "JBL Quantum", description: "HIDV1 GET 49/68；HIDV3 FF12 feature 000D" },
    ProtocolMeta { id: "drivercore", name: "DriverCore", description: "FFFF:0000 Feature 0：SET 00 00 00 02 02 00 83 → GET" },
    ProtocolMeta { id: "solakaka", name: "Solakaka / ELAN", description: "000A:0000 被动帧 04 LL 01 01 PP CC" },
    ProtocolMeta { id: "sprime", name: "Sprime / Ninjutso", description: "Feature 5 + 命令 15 状态查询" },
    ProtocolMeta { id: "niceboy", name: "Niceboy MW400", description: "Report 05 24 FA 48，电压换算 10% 档位" },
    ProtocolMeta { id: "endgame", name: "Endgame Gear 4K", description: "FF01:0002 Feature A1：B4 读电量，0F 复位探测" },
    ProtocolMeta { id: "scyrox", name: "Scyrox", description: "输出报告 08 读配置档，活动档电量在第 20 字节" },
    ProtocolMeta { id: "dexp", name: "DEXP", description: "FF0F:0001 上 report 0E 20 状态帧" },
    ProtocolMeta { id: "vaxee", name: "VAXEE / ZYGEN", description: "Feature 0E A5：0B 读电量、10 读充电" },
    ProtocolMeta { id: "pressplay", name: "Press Play / AJAZZ NearLink", description: "FFB2:0001 report 06：ICARUS 06 05 26，AJAZZ 06 FA" },
    ProtocolMeta { id: "turtlebeach", name: "Turtle Beach", description: "RACE 0x9942/0x9902 + CoAP GSI JSON（Stealth 700 Gen 3）" },
    ProtocolMeta { id: "mhmodern", name: "MCHOSE 现代", description: "FF01:0001 上的输出报告 4D，命令 0x0900 读设备信息" },
    ProtocolMeta { id: "astro", name: "ASTRO A50/A20", description: "FF32/FF31:0074 报告 02：0C 帧 / 7C 电量 / 72 UI" },
    ProtocolMeta { id: "mcha5", name: "MCHOSE A5 一代", description: "FFFF 页 Feature 0 + 命令 0x83（2023 系）" },
    ProtocolMeta { id: "mcg3", name: "MCHOSE G3", description: "FF01:0010 输出 55 30 A5 0B" },
    ProtocolMeta { id: "mhkb", name: "MCHOSE GLW 键盘", description: "0001:0000 上的 55/AA 帧，func config 读电量" },
    ProtocolMeta { id: "gn", name: "GN Protocol（Jabra / Poly）", description: "05 dst 00 seq 42 12 02 → [flags][电量]" },
    ProtocolMeta { id: "darmoshark", name: "Darmoshark", description: "Feature 0x51 的 03 bond / 06 identify" },
    ProtocolMeta { id: "rawm", name: "RAWM / SADES", description: "FF00:0001 的 RAWM HUB 事件流（QUERY 返回 JSON）" },
    ProtocolMeta { id: "finalmouse", name: "Finalmouse", description: "xpanel 帧：80|命令，状态帧 5/36/37/38" },
    ProtocolMeta { id: "keychron", name: "Keychron", description: "键盘 FF60 的 B2/A4；鼠标 Launcher 的 01/41 帧" },
    ProtocolMeta { id: "keychronkb", name: "Keychron 键盘（QMK 补丁）", description: "KC_GET_BATTERY 补丁后由 A4 返回电量" },
    ProtocolMeta { id: "razers", name: "Razer 耳机", description: "Avnera Feature FF，或 02 帧的 21/2A 查询" },
    ProtocolMeta { id: "incott", name: "Incott / Wraith", description: "FF05:0001 状态帧 09（压缩 / 老两种布局）" },
    ProtocolMeta { id: "gamesir", name: "GameSir 手柄", description: "FF7A 的 01 01 / BaseInfo；Cyclone 2 用 FFF0:0040" },
    ProtocolMeta { id: "bitdo", name: "8BitDo 手柄", description: "D-input 第 14 字节；X-input 走 FF7A 的 81 04 21 01" },
    ProtocolMeta { id: "beitong", name: "BEITONG 手柄", description: "00FF:0003 报告 02，半字节置换后的 02 15" },
    ProtocolMeta { id: "flydigi", name: "Flydigi 手柄", description: "FFA0:0001 的 5A A5 01 信息查询" },
    ProtocolMeta { id: "switchpro", name: "Switch Pro 手柄", description: "报告 0x30 第 2 字节的档位与充电位" },
    ProtocolMeta { id: "sapjoy", name: "GameSir SAPJoy", description: "FFA0:0001 的 07 03 0A 01 设备信息帧" },
    ProtocolMeta { id: "ps", name: "Sony DualShock / DualSense", description: "输入报告的档位字节（DS4 30/32、DualSense 53/54）" },
    ProtocolMeta { id: "g435", name: "Logitech G435（0ADF）", description: "CRC-16 帧 + PA 会话 + GET_BATTERY 电压" },
    ProtocolMeta { id: "g735", name: "Logitech G735（0AD8）", description: "Centurion F2 报告封装的 HID++ 0x0104" },
    ProtocolMeta { id: "steamctl", name: "Steam Controller", description: "输入报告 0x01 / 0x43 里的电量字节" },
    ProtocolMeta { id: "inzone", name: "Sony INZONE", description: "FF04 报告 02 的 HCI 事件 04（第一代只开放串口）" },
    ProtocolMeta { id: "pslink", name: "PlayStation Link", description: "Feature 82/A0/B0，字节 55 的双耳塞档位" },
    ProtocolMeta { id: "akko", name: "Akko / CHERRY", description: "FF1C:0092 的 1A 查询（校验和 + 03 00 00 55）" },
    ProtocolMeta { id: "royuan", name: "Rongyuan 接收器", description: "FFFF:0002 Feature 0 的 F7 双槽位状态" },
    ProtocolMeta { id: "mcl7u", name: "MCHOSE 0x12（L7 Ultra+）", description: "FF01:0001 Feature 0x12，载荷整体取反" },
    ProtocolMeta { id: "maono", name: "MAONO PD200W", description: "000C:0001 的 C4 帧，电池寄存器 0x0042" },
    ProtocolMeta { id: "hero68", name: "AULA HERO 68 Air", description: "09 66 链路：4 数据帧 + trailer，逐帧 ACK" },
    ProtocolMeta { id: "zowie", name: "ZOWIE", description: "04A5 的 A5 03：mV + 电量（EC-CW 系）" },
    ProtocolMeta { id: "fractal", name: "Fractal Scape", description: "02 <类型> 21 的 GET_DEVICE_STATE" },
    ProtocolMeta { id: "zebronics", name: "Compx Zebronics", description: "FF02:0002 Feature 06 的 7 字节状态" },
    ProtocolMeta { id: "cmice", name: "Cooler Master", description: "46 81 00 → 47 81 状态报告" },
    ProtocolMeta { id: "semico", name: "Semico 键盘", description: "AA 55 CC 33 0E 只读状态查询" },
    ProtocolMeta { id: "wobkey", name: "Wobkey Rainy75", description: "FF60 的 BE 93 使能 + BE BB 遥测" },
];

pub fn meta(id: &str) -> Option<&'static ProtocolMeta> {
    PROTOCOLS.iter().find(|p| p.id == id)
}

/// 依据 VID/PID 猜测候选协议（顺序即尝试顺序）。
pub fn candidates(dev: &DeviceInfo, override_id: Option<&str>) -> Vec<&'static str> {
    if let Some(id) = override_id {
        if let Some(m) = meta(id) {
            return vec![m.id];
        }
    }
    let mut v: Vec<&'static str> = Vec::new();
    // 内置设备库：型号级精确匹配优先（只采用本项目已经实现的协议族）
    if let Some(p) = registry::proto(dev.vendor_id, dev.product_id) {
        if meta(p).is_some() {
            v.push(p);
        }
    }
    match dev.vendor_id {
        0x1532 => {
            v.push("razer");
            v.push("razers");
        }
        0x3554 => {
            // LAMZU 在 3554 上也用 DriverCore，所以 Compx 之后补一次
            v.push("nordic52");
            v.push("nordic54");
            v.push("drivercore");
        }
        0x373b | 0x25a7 => {
            v.push("nordic52");
            v.push("nordic54");
        }
        0x2023 => v.push("mcha5"),
        0x5253 => v.push("mcl7u"),
        0x3837 => {
            v.push("mhmodern");
            v.push("mcg3");
            v.push("mhkb");
            v.push("mchose");
            v.push("cm55");
            v.push("nordic52");
        }
        0x1038 => v.push("steelseries"),
        0x19f5 => v.push("nuphy"),
        0x1d57 => v.push("xenta"),
        0x2e3c => v.push("rkmg"),
        0x1e7d => v.push("roccat"),
        0x0db0 => v.push("msi"),
        0x1a2c => v.push("semico"),
        0x320f => {
            v.push("evision");
            v.push("xenta");
        }
        0x260d | 0x25a7 => v.push("compxfeat"),
        0x0b05 => v.push("rog"),
        0x9886 => v.push("astro"),
        0x046d => {
            v.push("hidpp2");
            v.push("hidpp1");
        }
        0x373e | 0x36a7 => v.push("drivercore"),
        0x04f3 => v.push("solakaka"),
        0x093a => v.push("incott"),
        0x1915 => {
            v.push("sprime");
            v.push("rawm");
        }
        0x3537 => {
            v.push("gamesir");
            v.push("sapjoy");
        }
        0x2dc8 => v.push("bitdo"),
        0x37d7 => v.push("flydigi"),
        0x054c => {
            v.push("ps");
            v.push("inzone");
            v.push("pslink");
        }
        0x057e => v.push("switchpro"),
        0x28de => v.push("steamctl"),
        0x3151 => v.push("royuan"),
        0x352f => v.push("maono"),
        0x33e4 => v.push("nordic52"),
        0x35bb => v.push("nordic52"),
        0x20bc => v.push("beitong"),
        0x3367 => v.push("endgame"),
        0x32c2 => v.push("dexp"),
        0x248a => v.push("darmoshark"),
        0x3057 => v.push("vaxee"),
        0x7768 => v.push("pressplay"),
        0x0b0e | 0x047f => v.push("gn"),
        0x10f5 => v.push("turtlebeach"),
        0x395a => v.push("scyrox"),
        0x361d => v.push("finalmouse"),
        0x04a5 => v.push("zowie"),
        0x36bc => v.push("fractal"),
        0x2516 => v.push("cmice"),
        0x3434 => {
            v.push("keychron");
            v.push("keychronkb");
        }
        0x24ae => v.push("rapoo"),
        0x3329 | 0x3738 => v.push("race"),
        0x1e71 => v.push("nzxt"),
        0x3654 => v.push("darkrim"),
        0x36f9 => {
            v.push("crociris");
            v.push("cm55");
        }
        0x0ecb => v.push("jbl"),
        0x372e => {
            v.push("hero68");
            v.push("beiying");
        }
        0x36b0 => {
            v.push("pmo");
            v.push("wobkey");
        }
        0x05ac | 0x0c45 | 0x342d | 0x36b0 | 0x6d66 | 0x362d | 0x55d4 => v.push("sonix"),
        0x03f0 => v.push("hyperx"),
        0x1b1c => v.push("corsair"),
        0x258a => v.push("glorious"),
        0x1956 => v.push("a4tech"),
        // THI / iKF / C-Media 系耳机
        0x0e6a | 0x0c76 | 0x1b3f | 0x054c | 0x1395 => {
            v.push("cm55");
            v.push("mchose");
        }
        0x38ee | 0x046a => v.push("akko"),
        0x38a6 | 0x384c | 0x04d9 | 0x1ea7 | 0x30fa => {
            v.push("aula");
            v.push("aulakb");
            v.push("cm55");
            v.push("nordic52");
        }
        _ => {}
    }
    // 通用兜底：几乎所有带厂商页的设备都值得试一遍
    for id in ["aula", "aulakb", "nordic52", "cm55", "nordic54", "hidpp2", "razer", "mchose", "glorious", "steelseries", "hyperx"] {
        if !v.contains(&id) {
            v.push(id);
        }
    }
    v.push("realtek");
    v.push("hidusage");
    v.push("winbattery");
    v
}

/// 选择用于某协议的最佳 collection。
pub fn pick_iface<'a>(dev: &'a DeviceInfo, proto: &str) -> Option<&'a HidInterface> {
    let ifaces = &dev.interfaces;
    match proto {
        "hero68" => ifaces
            .iter()
            .find(|i| i.output_len >= 20 && i.input_len >= 20 && i.usage_page >= 0xff00)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 20 && i.input_len >= 20)),
        "maono" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x000c && i.usage == 0x0001 && i.output_len >= 9)
            .or_else(|| ifaces.iter().find(|i| i.interface_number == 3 && i.output_len >= 9)),
        "mcl7u" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff01 && i.usage == 0x0001 && i.feature_len >= 65)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 65 && i.usage_page >= 0xff00)),
        "akko" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff1c && i.usage == 0x0092 && i.output_len >= 32)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff1c && i.output_len >= 32))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 32 && i.usage_page >= 0xff00)),
        "inzone" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff04 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff04))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "pslink" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff01 && i.usage == 0x0020)
            .or_else(|| ifaces.iter().find(|i| i.interface_number == 3 && i.feature_len >= 64))
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 64)),
        "hidpp2" | "hidpp1" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x01)
            .or_else(|| ifaces.iter().find(|i| i.usage == 0x02 && i.usage_page <= 0x01))
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00)),
        "aula" => aula::pick_mouse(ifaces).or_else(|| aula::pick_keyboard(ifaces)),
        "aulakb" => aula::pick_keyboard(ifaces),
        "razer" => ifaces
            .iter()
            .find(|i| i.feature_len >= 90)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00)),
        "nordic52" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff02 && (i.usage == 0x02 || i.usage == 0x01))
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff02))
            .or_else(|| ifaces.iter().find(|i| i.output_len == 17)),
        "nordic54" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff05)
            .or_else(|| ifaces.iter().find(|i| i.output_len == 64 && i.usage_page >= 0xff00)),
        "cm55" | "mchose" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff90)
            .or_else(|| {
                ifaces
                    .iter()
                    .filter(|i| i.usage_page >= 0xff00 && i.output_len >= 17)
                    .max_by_key(|i| i.output_len)
            })
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 17))
            // C-Media 耳机只有 0x0C:0x01 通道可写，且报告长度 32
            .or_else(|| {
                ifaces
                    .iter()
                    .find(|i| i.usage_page == 0x000c && i.output_len >= 8)
            }),
        "realtek" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff01)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.input_len >= 16)),
        "steelseries" | "hyperx" | "corsair" | "glorious" | "a4tech" => ifaces
            .iter()
            .find(|i| i.usage_page >= 0xff00 && i.input_len >= 8)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 8 && i.input_len <= 64)),
        "hidusage" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x06 && i.usage == 0x20)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0x85)),
        "nuphy" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && i.usage == 0x0000 && i.output_len >= 9)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0x0001 && i.output_len >= 9)),
        // Xenta 的帧走 usage 000A（部分型号走 FF00:0001 且只能读）
        "xenta" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x000a && i.input_len >= 5)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff00 && i.input_len >= 5))
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 5 && i.input_len <= 16)),
        "machenike" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x008c && i.usage == 1)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 21)),
        "rkmg" => ifaces
            .iter()
            .find(|i| (i.usage_page == 0xff00 || i.usage_page == 0xfff2) && i.usage == 1 && i.output_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "wobkey" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff60 && i.usage == 0x0061 && i.output_len >= 256)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 256)),
        "zowie" => ifaces
            .iter()
            .find(|i| i.usage_page >= 0xff00 && i.output_len >= 3)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 3)),
        "fractal" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001 && i.output_len >= 3)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 24 && i.usage_page >= 0xff00)),
        "zebronics" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002 && i.feature_len >= 6)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 6)),
        "cmice" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff0a)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 3)),
        "semico" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002 && i.output_len >= 7)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 7 && i.input_len >= 7)),
        "royuan" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffff && i.usage == 0x0002 && i.feature_len >= 8)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 8 && i.usage_page >= 0xff00)),
        "roccat" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 1 && i.input_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.input_len >= 64)),
        "msi" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff0d && i.usage == 0x00b0)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff10 && i.usage == 0x0006))
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "sonix" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff60 && i.usage == 0x0061 && i.output_len >= 32)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff60 && i.usage == 0x0061))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 32 && i.input_len >= 32)),
        "compxfeat" => compxfeat::pick(ifaces),
        "pmo" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff60 && i.usage == 0x0061 && i.output_len >= 33)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff60 && i.usage == 0x0061)),
        "beiying" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 1 && i.feature_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 64)),
        "rog" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001 && i.input_len >= 12)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.input_len >= 12)),
        "rapoo" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0002)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff00 && i.input_len >= 7)),
        "race" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff13 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff13)),
        "nzxt" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffca && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 32)),
        "darkrim" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff02 && i.usage == 0x0002 && i.input_len >= 11)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff02 && i.input_len >= 11)),
        "crociris" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff0a && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff0a)),
        "drivercore" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffff && i.feature_len >= 65)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 65 && i.usage_page >= 0xff00)),
        "solakaka" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x000a && i.usage == 0x0000 && i.input_len >= 12)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 12 && i.input_len <= 40)),
        "sprime" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffa0 && i.usage == 1 && i.feature_len >= 32)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 32)),
        "niceboy" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && i.usage == 0x0000 && i.output_len >= 33)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 33 && i.usage_page <= 0x01)),
        "endgame" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff01 && i.usage == 0x0002 && i.feature_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 64)),
        "dexp" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff0f && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 16 && i.output_len <= 32)),
        "pressplay" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffb2 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "astro" => ifaces
            .iter()
            .find(|i| (i.usage_page == 0xff32 || i.usage_page == 0xff31) && i.usage == 0x0074)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "mcha5" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffff && i.feature_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 64 && i.usage_page >= 0xff00)),
        "mcg3" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff01 && i.usage == 0x0010)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 11 && i.input_len >= 10)),
        "g435" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001 && i.output_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "g735" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff03 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.input_len >= 271)),
        "steamctl" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.input_len >= 15)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 15)),
        "ps" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && i.usage == 0x0005)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 33)),
        "sapjoy" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffa0 && i.usage == 0x0001 && i.output_len >= 32)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 32 && i.input_len >= 15)),
        "flydigi" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xffa0 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 12 && i.output_len >= 6 && i.usage_page >= 0xff00)),
        "switchpro" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && (i.usage == 0x04 || i.usage == 0x05) && i.input_len >= 13)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 13 && i.input_len <= 64)),
        "gamesir" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff7a || (i.usage_page == 0xfff0 && i.usage == 0x0040))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "bitdo" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && i.usage == 0x0005 && i.input_len >= 15)
            .or_else(|| ifaces.iter().find(|i| (i.usage_page == 0xff7a || i.usage_page == 0xffa0) && i.usage == 0x0001))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "beitong" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x00ff && i.usage == 0x0003)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.input_len >= 64)),
        "incott" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff05 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.input_len >= 9 && i.input_len <= 34)),
        "razers" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001 && i.feature_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64))
            .or_else(|| ifaces.iter().find(|i| i.interface_number == 5)),
        "keychron" | "keychronkb" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff60 && i.usage == 0x0061 && i.output_len >= 33)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff0a && i.usage == 0x0001))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 33 && i.usage_page >= 0xff00)),
        "finalmouse" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 5)),
        "rawm" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0001)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "darmoshark" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x008c && i.usage == 1 && i.feature_len >= 33)
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 33)),
        "gn" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && (i.usage == 0x05 || i.usage == 0x01) && i.output_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "mhkb" => ifaces
            .iter()
            .find(|i| i.usage_page == 0x0001 && i.usage == 0x0000 && i.output_len >= 32)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff31 && i.usage == 0x0074))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 32 && i.input_len >= 32)),
        "mhmodern" => ifaces
            .iter()
            .find(|i| (i.usage_page == 0xff01 || i.usage_page == 0xff80) && i.usage == 0x0001 && i.output_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 64 && i.usage_page >= 0xff00)),
        "turtlebeach" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff13 && i.usage == 0x0001 && i.interface_number == 3)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff13)),
        "vaxee" => ifaces
            .iter()
            .find(|i| i.feature_len >= 64)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00)),
        "scyrox" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff00 && i.usage == 0x0002)
            .or_else(|| ifaces.iter().find(|i| i.usage_page >= 0xff00 && i.output_len >= 64)),
        "jbl" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff12)
            .or_else(|| ifaces.iter().find(|i| i.interface_number == 5 && i.feature_len >= 2))
            .or_else(|| ifaces.iter().find(|i| i.feature_len >= 2)),
        "evision" => ifaces
            .iter()
            .find(|i| i.usage_page == 0xff1c && i.usage == 0x0092)
            .or_else(|| ifaces.iter().find(|i| i.usage_page == 0xff1c))
            .or_else(|| ifaces.iter().find(|i| i.output_len >= 32 && i.usage_page >= 0xff00)),
        _ => ifaces.iter().find(|i| i.usage_page >= 0xff00),
    }
}

/// 统一入口：读一次电量。
pub fn read_once(
    api: &hidapi::HidApi,
    dev: &DeviceInfo,
    proto: &str,
    override_iface: Option<&str>,
    timeout_ms: i32,
) -> Result<RawReading, String> {
    // 这两族要同时看多个集合 / 靠集合类型判断设备类别，直接把整台设备交给它们
    if proto == "compxfeat" {
        return compxfeat::read(api, dev, timeout_ms);
    }
    if proto == "rog" {
        return rog::read(api, dev, timeout_ms);
    }
    let iface = match override_iface {
        Some(p) => dev.interfaces.iter().find(|i| i.path == p),
        None => pick_iface(dev, proto),
    }
    .ok_or_else(|| format!("找不到适用于 {proto} 的 HID 接口"))?;

    let started = std::time::Instant::now();
    let result = match proto {
        "hidpp2" => hidpp::read_v2(api, iface, dev, timeout_ms),
        "hidpp1" => hidpp::read_v1(api, iface, dev, timeout_ms),
        "aula" => aula::read(api, iface, timeout_ms),
        "aulakb" => aula::read_keyboard(api, iface, timeout_ms),
        "razer" => razer::read(api, iface, timeout_ms),
        "nordic52" => nordic::read_52(api, iface, timeout_ms),
        "nordic54" => nordic::read_54(api, iface, timeout_ms),
        "cm55" => cm::read_cm55(api, iface, timeout_ms),
        "mchose" => cm::read_mchose(api, iface, timeout_ms),
        "realtek" => cm::read_realtek(api, iface, timeout_ms),
        "steelseries" => steelseries::read(api, iface, timeout_ms),
        "hyperx" => steelseries::read_hyperx(api, iface, timeout_ms),
        "corsair" => steelseries::read_corsair(api, iface, timeout_ms),
        "glorious" => generic::read_glorious(api, iface, timeout_ms),
        "a4tech" => generic::read_a4tech(api, iface, timeout_ms),
        "hidusage" => generic::read_hid_usage(api, iface, timeout_ms),
        "winbattery" => generic::read_win_battery(dev),
        "nuphy" => nuphy::read(api, iface, timeout_ms),
        "xenta" => xenta::read(api, iface, timeout_ms),
        "machenike" => machenike::read(api, iface, timeout_ms),
        "rkmg" => rkmg::read(api, iface, timeout_ms),
        "roccat" => roccat::read(api, iface, timeout_ms),
        "msi" => msi::read(api, iface, timeout_ms),
        "evision" => evision::read(api, iface, timeout_ms),
        "sonix" => sonix::read(api, iface, timeout_ms),
        "pmo" => pmo::read(api, iface, timeout_ms),
        "beiying" => beiying::read(api, iface, timeout_ms),
        "rapoo" => rapoo::read(api, iface, timeout_ms),
        "race" => race::read(api, iface, timeout_ms),
        "nzxt" => nzxt::read(api, iface, timeout_ms),
        "darkrim" => darkrim::read(api, iface, timeout_ms),
        "crociris" => crociris::read(api, iface, timeout_ms),
        "jbl" => jbl::read(api, iface, timeout_ms),
        "drivercore" => drivercore::read(api, iface, timeout_ms),
        "solakaka" => solakaka::read(api, iface, timeout_ms),
        "sprime" => sprime::read(api, iface, timeout_ms),
        "niceboy" => niceboy::read(api, iface, timeout_ms),
        "endgame" => endgame::read(api, iface, timeout_ms),
        "scyrox" => scyrox::read(api, iface, timeout_ms),
        "dexp" => dexp::read(api, iface, timeout_ms),
        "vaxee" => vaxee::read(api, iface, timeout_ms),
        "pressplay" => pressplay::read(api, iface, timeout_ms),
        "turtlebeach" => turtlebeach::read(api, iface, timeout_ms),
        "mhmodern" => mhmodern::read(api, iface, timeout_ms),
        "astro" => astro::read(api, iface, timeout_ms),
        "mcha5" => mcha5::read(api, iface, timeout_ms),
        "mcg3" => mcg3::read(api, iface, timeout_ms),
        "mhkb" => mhkb::read(api, iface, timeout_ms),
        "gn" => gn::read(api, iface, timeout_ms),
        "darmoshark" => darmoshark::read(api, iface, timeout_ms),
        "rawm" => rawm::read(api, iface, timeout_ms),
        "finalmouse" => finalmouse::read(api, iface, timeout_ms),
        "keychron" | "keychronkb" => keychron::read(api, iface, timeout_ms),
        "razers" => razers::read(api, iface, timeout_ms),
        "incott" => incott::read(api, iface, timeout_ms),
        "gamesir" => gamesir::read(api, iface, timeout_ms),
        "bitdo" => bitdo::read(api, iface, timeout_ms),
        "beitong" => beitong::read(api, iface, timeout_ms),
        "flydigi" => flydigi::read(api, iface, timeout_ms),
        "ps" => ps::read(api, iface, timeout_ms),
        "g435" => g435::read(api, iface, timeout_ms),
        "g735" => g735::read(api, iface, timeout_ms),
        "inzone" => inzone::read(api, iface, timeout_ms),
        "pslink" => pslink::read(api, iface, timeout_ms),
        "akko" => akko::read(api, iface, timeout_ms),
        "royuan" => royuan::read(api, iface, timeout_ms),
        "mcl7u" => mcl7u::read(api, iface, timeout_ms),
        "maono" => maono::read(api, iface, timeout_ms),
        "hero68" => hero68::read(api, iface, timeout_ms),
        "zowie" => zowie::read(api, iface, timeout_ms),
        "fractal" => fractal::read(api, iface, timeout_ms),
        "zebronics" => zebronics::read(api, iface, timeout_ms),
        "cmice" => cmice::read(api, iface, timeout_ms),
        "semico" => semico::read(api, iface, timeout_ms),
        "wobkey" => wobkey::read(api, iface, timeout_ms),
        "steamctl" => steamctl::read(api, iface, timeout_ms),
        "sapjoy" => sapjoy::read(api, iface, timeout_ms),
        "switchpro" => switchpro::read(api, iface, timeout_ms),
        other => Err(format!("未知协议 {other}")),
    };
    let _ = started;
    result
}

pub fn open(api: &hidapi::HidApi, path: &str) -> Result<hidapi::HidDevice, String> {
    let c = std::ffi::CString::new(path).map_err(|e| e.to_string())?;
    api.open_path(&c)
        .ok()
        .ok_or_else(|| format!("打开 HID 失败: {path}"))
}

/// 关闭前清空输入缓冲，避免后续读到旧数据。
pub fn drain(dev: &hidapi::HidDevice, max: usize) {
    let mut buf = [0u8; 512];
    for _ in 0..max {
        if dev.read_timeout(&mut buf, 3).unwrap_or(0) == 0 {
            break;
        }
    }
}

/// 去掉输入报告开头的 report id：hidapi 在无编号报告上会留下 0x00 前缀，
/// 各家驱动源码里的下标又假定 report id 已被剥掉，这里两种都兼容。
pub fn strip_rid<'a>(resp: &'a [u8], first: u8) -> Option<&'a [u8]> {
    if resp.is_empty() {
        return None;
    }
    if resp[0] == first {
        return Some(resp);
    }
    if resp[0] == 0x00 && resp.len() > 1 && resp[1] == first {
        return Some(&resp[1..]);
    }
    None
}

/// 读出 0..n 个输入报告（带整体超时）。
pub fn read_reports(dev: &hidapi::HidDevice, want: usize, timeout_ms: i32) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = [0u8; 512];
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(timeout_ms.max(50) as u64);
    while out.len() < want && std::time::Instant::now() < deadline {
        let remain = deadline.saturating_duration_since(std::time::Instant::now()).as_millis() as i32;
        let n = dev.read_timeout(&mut buf, remain.max(1)).unwrap_or(0);
        if n == 0 {
            break;
        }
        out.push(buf[..n].to_vec());
    }
    out
}

/// 调试：对某个设备跑遍候选协议，返回全部结果。
pub fn diagnose(api: &hidapi::HidApi, dev: &DeviceInfo) -> Vec<ProtocolTry> {
    let mut out = Vec::new();
    for proto in candidates(dev, None) {
        let m = meta(proto);
        let started = std::time::Instant::now();
        let res = read_once(api, dev, proto, None, 350);
        let elapsed = started.elapsed().as_millis() as u32;
        out.push(ProtocolTry {
            protocol: proto.to_string(),
            name: m.map(|m| m.name.to_string()).unwrap_or_else(|| proto.to_string()),
            ok: res.is_ok(),
            percent: res.as_ref().ok().map(|r| r.percent),
            state: res.as_ref().map(|r| r.state).unwrap_or(BatteryState::Unknown),
            voltage_mv: res.as_ref().ok().and_then(|r| r.voltage_mv),
            detail: match &res {
                Ok(r) => r.source.clone(),
                Err(e) => e.clone(),
            },
            raw: Vec::new(),
            elapsed_ms: elapsed,
        });
    }
    out
}