//! 设备库数据表：逐条对应上游 BatteryHub README「Supported devices」表格
//! （https://github.com/krisgfx9/Wireless-Device-Battery-Monitor），
//! 行号注释里的「行 N」就是该表格的第 N 行。
//!
//! proto 字段是首选协议族 id；填了但本项目还没实现的族会在接上实现后自动生效
//! （candidates() 只在 PROTOCOLS 里存在该 id 时才采用）。
use super::Model;

const MOUSE: &str = "mouse";
const KB: &str = "keyboard";
const COMBO: &str = "combo";
const HS: &str = "headset";
const BUDS: &str = "earbuds";
const PAD: &str = "controller";
const OTHER: &str = "other";

macro_rules! m {
    ($b:expr, $md:expr, $k:expr, $p:expr, $n:expr, $ids:expr) => {
        Model { brand: $b, model: $md, kind: $k, proto: $p, note: $n, ids: $ids }
    };
}

pub const MODELS: &[Model] = &[
    // ── 行 1-4 ──
    m!("NuPhy", "WH80", KB, "nuphy", "USB 19F5:A011 / 蓝牙 19F5:324A", &[(0x19F5, 0xA011), (0x19F5, 0x324A)]),
    m!("NuPhy", "Halo96 V2（需电量固件）", KB, "halo96", "2.4G 接收器 19F5:3247；出厂固件无电量", &[(0x19F5, 0x3247)]),
    m!("DARKRIM", "SHADOW 寸渊影弑", MOUSE, "darkrim", "USB 接收器 3654:6901；CRC 校验只读查询", &[(0x3654, 0x6901)]),
    m!("Inphic", "IN10R MAX / IN10 MAX", MOUSE, "xenta", "KP 8K 接收器 1D57:FA65；被动 Xenta 状态帧", &[(0x1D57, 0xFA65)]),
    // ── 行 5 ASTRO ──
    m!("ASTRO", "A50 X", HS, "astro", "基站 046D:0B0B", &[(0x046D, 0x0B0B)]),
    m!("ASTRO", "A50 Gen 5", HS, "astro", "基站 046D:0B1C", &[(0x046D, 0x0B1C)]),
    m!("ASTRO", "A50 Gen 4", HS, "astro", "基站 9886:002C / 002D / 002A", &[(0x9886, 0x002C), (0x9886, 0x002D), (0x9886, 0x002A)]),
    m!("ASTRO", "A50 Gen 3", HS, "astro", "基站 9886:0015 / 0014 / 0018 / 001D / 0026", &[(0x9886, 0x0015), (0x9886, 0x0014), (0x9886, 0x0018), (0x9886, 0x001D), (0x9886, 0x0026)]),
    m!("ASTRO", "A20 Wireless", HS, "astro", "基站 9886:0037–0045", &[(0x9886, 0x0037), (0x9886, 0x0038), (0x9886, 0x0039), (0x9886, 0x003A), (0x9886, 0x003B), (0x9886, 0x003C), (0x9886, 0x003D), (0x9886, 0x003E), (0x9886, 0x003F), (0x9886, 0x0040), (0x9886, 0x0041), (0x9886, 0x0042), (0x9886, 0x0043), (0x9886, 0x0044), (0x9886, 0x0045)]),
    // ── 行 6 Logitech ──
    m!("Logitech", "Unifying / Bolt / Lightspeed / Nano 无线外设", COMBO, "hidpp2", "046D 全系；HID++ 1.0 / 2.0", &[(0x046D, 0xFFFF)]),
    m!("Logitech", "PRO X3 SUPERSTRIKE 接收器", MOUSE, "hidpp2", "046D:C54F", &[(0x046D, 0xC54F)]),
    m!("Logitech", "G435（新版接收器）", HS, "hidpp2", "046D:0ADF；CRC-16 厂商报告 GET_BATTERY", &[(0x046D, 0x0ADF)]),
    m!("Logitech", "G735", HS, "hidpp2", "046D:0AD8；Centurion 厂商报告 F2 / 0x0104", &[(0x046D, 0x0AD8)]),
    m!("Logitech", "G435（Jieli 接收器，估算值）", HS, "", "4C4A:4155；无可读电量，按上次蓝牙读数估算", &[(0x4C4A, 0x4155)]),
    // ── 行 7 Razer ──
    m!("Razer", "无线鼠标 / 键盘 / 接收器", COMBO, "razer", "1532 全系 Synapse 特征报告", &[(0x1532, 0xFFFF)]),
    m!("Razer", "BlackShark V2 HyperSpeed / V2 Pro / V3 / V3 Pro / V3 X", HS, "razers", "V3 Pro Xbox 接收器 1532:0A55 / 线缆 0A4E", &[(0x1532, 0x0A55), (0x1532, 0x0A4E)]),
    m!("Razer", "Barracuda X (2021)", HS, "razers", "接收器 1532:0536；Avnera FF 特征报告", &[(0x1532, 0x0536)]),
    m!("Razer", "Barracuda X (2022)", HS, "razers", "接收器 1532:054E / 0550 / 0552", &[(0x1532, 0x054E), (0x1532, 0x0550), (0x1532, 0x0552)]),
    m!("Razer", "Barracuda X Chroma / Barracuda Pro", HS, "razers", "1532:0574 / 1532:053A / 1532:057D", &[(0x1532, 0x0574), (0x1532, 0x053A), (0x1532, 0x057D)]),
    // ── 行 8-10 ──
    m!("ROCCAT", "Syn Max Air", HS, "roccat", "接收器 1E7D:3A3F；Swarm 8A 07 06 01", &[(0x1E7D, 0x3A3F)]),
    m!("SteelSeries", "Arctis / Aerox / Prime / Rival 无线", COMBO, "steelseries", "1038 全系厂商 HID 报告", &[(0x1038, 0xFFFF)]),
    m!("SteelSeries", "Arctis Nova Pro Wireless / Nova 7 系", HS, "steelseries", "1038:225D", &[(0x1038, 0x225D)]),
    m!("SteelSeries", "Arctis Nova Elite", HS, "steelseries", "基站 1038:2244", &[(0x1038, 0x2244)]),
    m!("SteelSeries", "Aerox 5 Destiny 2 / Diablo IV", MOUSE, "steelseries", "1038:185C / 185E / 1860", &[(0x1038, 0x185C), (0x1038, 0x185E), (0x1038, 0x1860)]),
    m!("SteelSeries", "Aerox 3 CS2 Dragon Lore", MOUSE, "steelseries", "接收器 1038:1878 / 线缆 187A", &[(0x1038, 0x1878), (0x1038, 0x187A)]),
    m!("SteelSeries", "Aerox 3 Wireless Gen 2", MOUSE, "steelseries", "接收器 1038:1890 / 线缆 1892", &[(0x1038, 0x1890), (0x1038, 0x1892)]),
    m!("SteelSeries", "Prime / Prime Mini Wireless", MOUSE, "steelseries", "接收器 1038:1848 / 线缆 184A", &[(0x1038, 0x1848), (0x1038, 0x184A)]),
    m!("SteelSeries", "Arctis 7 / 其他无线耳机", HS, "steelseries", "1038:1726 / 172B", &[(0x1038, 0x1726), (0x1038, 0x172B)]),
    m!("Corsair", "Void / Void Pro / Void Elite / HS70 / HS80 / Slipstream 全系", COMBO, "corsair", "1B1C 全系", &[(0x1B1C, 0xFFFF)]),
    m!("Corsair", "Slipstream 接收器（Scimitar Elite SE Wireless / Dark Core RGB Pro SE）", MOUSE, "corsair", "1B1C:2B00", &[(0x1B1C, 0x2B00)]),
    m!("Corsair", "Sabre V2 Pro Ultralight Wireless", MOUSE, "corsair", "1B1C:2B2A", &[(0x1B1C, 0x2B2A)]),
    m!("Corsair", "Sabre v2 PRO WIRELESS MG", MOUSE, "corsair", "1B1C:2B34", &[(0x1B1C, 0x2B34)]),
    m!("Corsair", "Virtuoso / Void V2 / HS80 MAX 基站（Bragi）", HS, "corsair", "1B1C:1BDC", &[(0x1B1C, 0x1BDC)]),
    // ── 行 11-16 ──
    m!("Cooler Master", "MM712 / MM731", MOUSE, "", "2.4G 接收器或线缆；上游未列 VID:PID", &[(0x2516, 0xFFFF)]),
    m!("CROCIRIS", "X7 / X7 Ultra Max", MOUSE, "crox", "X7 Receiver 8K 36F9:AA20", &[(0x36F9, 0xAA20)]),
    m!("XIBERIA", "K03S Wireless 7.1", HS, "cm55", "接收器 36F9:C001；55 65 电量帧（与 MCHOSE 同族）", &[(0x36F9, 0xC001)]),
    m!("Press Play", "ICARUS V2 Nearlink", PAD, "pressplay", "接收器 7768:6434；蓝牙走 Windows", &[(0x7768, 0x6434)]),
    m!("HyperX", "Cloud / Pulsefire 无线耳机与鼠标", COMBO, "hyperx", "03F0 全系", &[(0x03F0, 0xFFFF)]),
    m!("HyperX", "Cloud III / Alpha / Flight S / Stinger Core / Core Wireless", HS, "hyperx", "03F0:0C8C / 0A8E / 0AB5", &[(0x03F0, 0x0C8C), (0x03F0, 0x0A8E), (0x03F0, 0x0AB5)]),
    m!("HyperX", "Pulsefire Haste 2 / 2 Mini", MOUSE, "hyperx", "接收器 03F0:0F98 / 线缆 03F0:0D97", &[(0x03F0, 0x0F98), (0x03F0, 0x0D97)]),
    m!("HyperX", "Pulsefire Haste Wireless（一代）", MOUSE, "hyperx", "接收器 03F0:028E / 线缆 03F0:048E", &[(0x03F0, 0x028E), (0x03F0, 0x048E)]),
    m!("HyperX", "Pulsefire Dart 及其他 0951 型号", MOUSE, "hyperx", "0951:16E1 / 1713 / 173F", &[(0x0951, 0x16E1), (0x0951, 0x1713), (0x0951, 0x173F)]),
    // ── 行 17-19 ──
    m!("Glorious", "Model O / O- / D / D- / O2 / D2 PRO Wireless", MOUSE, "glorious", "258A 全系", &[(0x258A, 0xFFFF)]),
    m!("Redragon", "M602-KS", MOUSE, "nordic52", "2.4G 接收器 258A:002F", &[(0x258A, 0x002F)]),
    m!("Kysona / LAMZU / Pulsar / ATK VXE / Hitscan / Chimera", "M600 / Mercury / Maya / Thorn / Atlantis / X3 Pro / R1 系 / F1 Extreme / Hyperlight", MOUSE, "nordic52", "3554 全系 Compx 17 字节帧 08 17", &[(0x3554, 0xFFFF)]),
    m!("Pulsar / ATK VXE", "Chimera V2 / Zaopin 8K / R1 SE+ 线缆", MOUSE, "nordic52", "3554:F512 / F527 / F58F / F58A / F55D，373B:1085 / 1272", &[(0x3554, 0xF512), (0x3554, 0xF527), (0x3554, 0xF58F), (0x3554, 0xF58A), (0x3554, 0xF55D), (0x373B, 0x1085), (0x373B, 0x1272)]),
    // ── 行 20-24 Pulsar ──
    m!("Pulsar", "ZYWOO The Chosen X（PRO Dongle）", MOUSE, "nordic52", "接收器 3710:5405", &[(0x3710, 0x5405)]),
    m!("Pulsar", "ZYWOO The Chosen X（有线）", MOUSE, "nordic52", "3710:7401", &[(0x3710, 0x7401)]),
    m!("Pulsar", "X2 / X2H / X2N / X3 / Xlite CrazyLight", MOUSE, "nordic52", "8K Dongle Gen.2 3710:5406", &[(0x3710, 0x5406)]),
    m!("Pulsar", "X2 V3 / X2 V3 eS", MOUSE, "nordic52", "接收器 3710:5402 / 5403，线缆 3402 / 3406", &[(0x3710, 0x5402), (0x3710, 0x5403), (0x3710, 0x3402), (0x3710, 0x3406)]),
    m!("Pulsar", "Feinmann FO1 / 8K", MOUSE, "nordic52", "3710:5404", &[(0x3710, 0x5404)]),
    // ── 行 25-30 ATK ──
    m!("ATK / VXE", "R1 NK 等 NearLink 鼠标", MOUSE, "nearlink", "NK 鼠标 NANO 接收器 373B:1216（NearLink 未实现）", &[(0x373B, 0x1216)]),
    m!("ATK / VXE", "Zero（USB / 8K L0、L1）", MOUSE, "nordic54", "373B:1154 / 124F / 1155", &[(0x373B, 0x1154), (0x373B, 0x124F), (0x373B, 0x1155)]),
    m!("ATK / VXE", "8K Nano Dongle 全系", MOUSE, "nordic52", "373B:1178", &[(0x373B, 0x1178)]),
    m!("ATK", "N9 Pro / N9 Ultra（一代耳机）", HS, "", "上游未列 VID:PID（ATK 耳机协议未实现）", &[]),
    m!("ATK", "Mercury I / M1", MOUSE, "nordic52", "2.4G 接收器 373B:107C", &[(0x373B, 0x107C)]),
    m!("ATK", "其他 373B 接收器（A87 Pro / MAD60 / A98 Pro / YOGO 75 / REKT Hiro 60）", KB, "sonix", "373B:111F / 1053 / 1151 / 11FF / 1193 / 1204", &[(0x373B, 0x111F), (0x373B, 0x1053), (0x373B, 0x1151), (0x373B, 0x11FF), (0x373B, 0x1193), (0x373B, 0x1204)]),
    m!("G-Wolves", "Fenrir / HTX / HTS / HSK / HTR / Lycan / WARG / VUK", MOUSE, "nordic52", "含 8K 接收器；上游未列 VID:PID", &[]),
    // ── 行 31-34 ──
    m!("Keychron", "M1 / M2 / M3 / M4 / M6 / M7 / M5 8K / G6 HE 8K / Nape Pro", MOUSE, "keychron", "接收器 3434:D026 / D028 / D029 / D030 / D031 / D033 / D038 / D062", &[(0x3434, 0xD026), (0x3434, 0xD028), (0x3434, 0xD029), (0x3434, 0xD030), (0x3434, 0xD031), (0x3434, 0xD033), (0x3434, 0xD038), (0x3434, 0xD062)]),
    m!("Keychron", "K5 Max / Q6 Ultra 8K 无线键盘", KB, "keychronkb", "3434:0A50 / 3434:1260（需 QMK 电量补丁）", &[(0x3434, 0x0A50), (0x3434, 0x1260)]),
    m!("Keychron", "BM25 / M6S / M3 mini 等其他型号", MOUSE, "keychron", "Link-KM 接收器 3434:D026 / D029；M3 线缆 3434:D033", &[]),
    m!("CHERRY", "MX 3.0S Wireless 键盘", KB, "cherry", "接收器 046A:00EA / 线缆 046A:00E3", &[(0x046A, 0x00EA), (0x046A, 0x00E3)]),
    m!("CHERRY XTRFY", "无线鼠标", MOUSE, "cherry", "1K 接收器 046A:0330", &[(0x046A, 0x0330)]),
    m!("Arbiter Studio", "Akitsu / Akitsu 3950 / Akitsu Medium", MOUSE, "drivercore", "373E:0009 / 000A / 0038 / 0039 / 0066 / 0067", &[(0x373E, 0x0009), (0x373E, 0x000A), (0x373E, 0x0038), (0x373E, 0x0039), (0x373E, 0x0066), (0x373E, 0x0067)]),
    // ── 行 36-40 ──
    m!("Endgame Gear", "OP1w 4K / XM2w 4K / XM2we", MOUSE, "endgame", "4K 接收器；XM2we 接收器 3367:1961", &[(0x3367, 0x1961)]),
    m!("ATK / VGN / Feker / Wobkey", "V75X / S99 / V98 Pro / N75 Pro / VXE75 / V87 / Alice80 / Rainy 75", KB, "evision", "2.4G 接收器 320F:5088 / 线缆 320F:5055", &[(0x320F, 0x5088), (0x320F, 0x5055)]),
    m!("ATK", "Z87 键盘", KB, "sonix", "2.4G 接收器 373B:1012", &[(0x373B, 0x1012)]),
    m!("ATK", "V100 键盘", KB, "sonix", "2.4G 接收器 373B:305F", &[(0x373B, 0x305F)]),
    m!("Redragon", "K1NG M999（Evision 控制器）", KB, "evision", "2.4G 接收器 320F:226F", &[(0x320F, 0x226F)]),
    // ── 行 41-52 ──
    m!("Audeze", "Maxwell / Maxwell 2 / Maxwell Xbox", HS, "audeze", "3329:4B18 / 4B19 / 4B1A / 4B1E / 4B29", &[(0x3329, 0x4B18), (0x3329, 0x4B19), (0x3329, 0x4B1A), (0x3329, 0x4B1E), (0x3329, 0x4B29)]),
    m!("ENDORFY", "Viro Wireless", HS, "endorfy", "2.4G 接收器 3738:0072", &[(0x3738, 0x0072)]),
    m!("Turtle Beach", "Stealth 700 Gen 3", HS, "turtle", "发射器 10F5:2251 / 2262，线缆 10F5:2253", &[(0x10F5, 0x2251), (0x10F5, 0x2262), (0x10F5, 0x2253)]),
    m!("AKG", "N9 Hybrid", HS, "jbl", "USB 接收器 0ECB:20D9", &[(0x0ECB, 0x20D9)]),
    m!("NZXT", "Lift Elite Wireless", MOUSE, "nzxt", "接收器 1E71:2101 / 线缆 1E71:2129", &[(0x1E71, 0x2101), (0x1E71, 0x2129)]),
    m!("Poly / Plantronics", "Voyager 8200 UC（BT600 适配器）", HS, "gn", "047F:02EE / 047F:02F7", &[(0x047F, 0x02EE), (0x047F, 0x02F7)]),
    m!("WLMouse", "YING / Beast X 8K / Mini / Pro / MAX / V2 / G / Sword X", MOUSE, "drivercore", "36A7:A856 / A860 / A861 / A868 / A869 / A874 / A882", &[(0x36A7, 0xA856), (0x36A7, 0xA860), (0x36A7, 0xA861), (0x36A7, 0xA868), (0x36A7, 0xA869), (0x36A7, 0xA874), (0x36A7, 0xA882)]),
    m!("VAXEE", "ZYGEN NP-01 / NP-01S V2 Wireless", MOUSE, "vaxee", "4K 接收器 3057:1002 / 8K 接收器 3057:2002 / 线缆 3057:1011", &[(0x3057, 0x1002), (0x3057, 0x2002), (0x3057, 0x1011)]),
    m!("Finalmouse", "UltralightX / Starlight X", MOUSE, "finalmouse", "361D:0100 / 0300 / 0301", &[(0x361D, 0x0100), (0x361D, 0x0300), (0x361D, 0x0301)]),
    m!("Scyrox", "V12M", MOUSE, "scyrox", "2.4G 接收器 395A:0006", &[(0x395A, 0x0006)]),
    m!("HECATE", "G5M PRO 等游戏鼠标（USB 线缆）", MOUSE, "hecate", "35BB:D3FA / D3FB / D3FC / D3FD", &[(0x35BB, 0xD3FA), (0x35BB, 0xD3FB), (0x35BB, 0xD3FC), (0x35BB, 0xD3FD)]),
    m!("Rongyuan / MonsGeek", "MonsGeek 2.4G 无线键盘", KB, "royuan", "3151:4011（另见行 91 的 3151:402D / 5007）", &[(0x3151, 0x4011)]),
    // ── 行 53-58 ──
    m!("Redragon", "M916 Pro 1K / M913 Impact Elite / G49（Compx）", MOUSE, "nordic52", "Compx 2.4G 接收器（行 55 同族）", &[]),
    m!("Taidu 钛度", "TSG808", MOUSE, "compxfeat", "Compx 2.4G 接收器 3554:F5D5", &[(0x3554, 0xF5D5)]),
    m!("Areson / Redragon", "M915RGB-WL / Storm Pro M808-KS / M913 Impact Elite", MOUSE, "compxfeat", "接收器 25A7:FA07 / FA08", &[(0x25A7, 0xFA07), (0x25A7, 0xFA08)]),
    m!("XTRFY", "M4 RGB Wireless", MOUSE, "compxfeat", "接收器 25A7:FA99", &[(0x25A7, 0xFA99)]),
    m!("Ninjutso", "Sora / Sora V2 / Ten / Ten Air", MOUSE, "ninjutso", "1915:AE11 / AE1C，093A:E020 / EB01，Delux M800 Pro 接收器 248A:5B2F", &[(0x1915, 0xAE11), (0x1915, 0xAE1C), (0x093A, 0xE020), (0x093A, 0xEB01), (0x248A, 0x5B2F)]),
    m!("Sprime", "PM1", MOUSE, "sprime", "接收器 1915:AC1C / AD8C", &[(0x1915, 0xAC1C), (0x1915, 0xAD8C)]),
    m!("RAWM / SADES", "Leviathan V4 / ES21 / ER21 / G11 / Dagger", MOUSE, "rawm", "HS Receiver 1915:2346；RAWM 接收器 1915:232A–234B", &[(0x1915, 0x2346), (0x1915, 0x232A), (0x1915, 0x234B)]),
    // ── 行 59-63 AULA / DAREU / SONiX ──
    m!("AULA", "F75 / F87 Pro / F99 键盘", KB, "mhkb", "2.4G 接收器；0x13 帧命令 0x4A", &[]),
    m!("AULA", "X9 Ultra / V9 系（8K Dongle）", MOUSE, "aula", "320F:22A0", &[(0x320F, 0x22A0)]),
    m!("DAREU", "EM901X / A980 Pro / A950 Wing / A84 / EK75 Pro", COMBO, "compxfeat", "260D:1074 / 1090 / 1131 / 1148 / 1154 / 1196 / 0022 / 0042 / 0046", &[(0x260D, 0x1074), (0x260D, 0x1090), (0x260D, 0x1131), (0x260D, 0x1148), (0x260D, 0x1154), (0x260D, 0x1196), (0x260D, 0x0022), (0x260D, 0x0042), (0x260D, 0x0046)]),
    m!("AJAZZ / AULA / EPOMAKER", "AK820 MAX / AK820 Pro / EA75 / F108 Pro / AK980 V2 / P75", KB, "sonix", "05AC:024F、0C45:FEFE / FDFD、342D:E479", &[(0x05AC, 0x024F), (0x0C45, 0xFEFE), (0x0C45, 0xFDFD), (0x342D, 0xE479)]),
    m!("EPOMAKER", "Galaxy100", KB, "sonix", "342D:E489（interface 2）", &[(0x342D, 0xE489)]),
    m!("RSQ", "RSQ_20055_2.4G", KB, "sonix", "342D:E411（interface 1）", &[(0x342D, 0xE411)]),
    m!("Royal Kludge", "R75", KB, "sonix", "342D:E485", &[(0x342D, 0xE485)]),
    m!("Redragon", "Arlokks K742B", KB, "sonix", "342D:E4BC", &[(0x342D, 0xE4BC)]),
    m!("Generic", "M1 V5 VIA", KB, "sonix", "342D:E4C2 / 342D:E4C5", &[(0x342D, 0xE4C2), (0x342D, 0xE4C5)]),
    m!("Lucky", "Lucky65 V2", KB, "sonix", "342D:E407", &[(0x342D, 0xE407)]),
    m!("Lofree", "Flow2（SONiX 接收器）", KB, "sonix", "388D:0003", &[(0x388D, 0x0003)]),
    m!("MSI", "FORGE TKL W FRIEREN EDITION", KB, "sonix", "0DB0:0CA0", &[(0x0DB0, 0x0CA0)]),
    m!("Essential", "Essential75", KB, "sonix", "36B0:30BD", &[(0x36B0, 0x30BD)]),
    m!("NUT", "NUT65", KB, "sonix", "342D:E51A", &[(0x342D, 0xE51A)]),
    m!("Royal Kludge", "RK 2.4G Dongle", KB, "sonix", "342D:E487", &[(0x342D, 0xE487)]),
    m!("WEIKAV", "MAX102", KB, "sonix", "342D:E537", &[(0x342D, 0xE537)]),
    m!("NuPhy", "Air75 V2", KB, "sonix", "19F5:3245", &[(0x19F5, 0x3245)]),
    m!("SKN", "Qinglong", KB, "sonix", "362D:D028", &[(0x362D, 0xD028)]),
    m!("Lemokey", "Link", KB, "sonix", "362D:D030", &[(0x362D, 0xD030)]),
    m!("Generic", "Wireless Link", KB, "sonix", "362D:D101", &[(0x362D, 0xD101)]),
    m!("Generic", "Spade65 QMK 2.4GHz", KB, "sonix", "342D:E49F", &[(0x342D, 0xE49F)]),
    m!("MSI", "FORGE GK600 TKL WIRELESS", KB, "sonix", "0DB0:8A8F", &[(0x0DB0, 0x8A8F)]),
    m!("W-SOFLE", "W-SOFLE 键盘", KB, "sonix", "55D4:0664", &[(0x55D4, 0x0664)]),
    m!("CM81", "Zeno", KB, "sonix", "FFFE:003D", &[(0xFFFE, 0x003D)]),
    m!("Vortex", "NS75", KB, "sonix", "FFFE:0047", &[(0xFFFE, 0x0047)]),
    m!("Zoom", "Zoom 75", KB, "sonix", "6D66:8888", &[(0x6D66, 0x8888)]),
    m!("Meletrix", "Zoom64", KB, "sonix", "6D66:8572", &[(0x6D66, 0x8572)]),
    m!("CIDOO", "QK104 PRO / QK61", KB, "sonix", "36B0:3122 / 36B0:3035", &[(0x36B0, 0x3122), (0x36B0, 0x3035)]),
    m!("EPOMAKER", "TIDE 75", KB, "sonix", "342D:E471", &[(0x342D, 0xE471)]),
    m!("NuPhy", "Halo75 V2", KB, "sonix", "19F5:32F5", &[(0x19F5, 0x32F5)]),
    m!("Linky", "Linky87", KB, "sonix", "36B0:3005", &[(0x36B0, 0x3005)]),
    m!("IO Custom", "IO Custom 68 2.4G", KB, "sonix", "342D:EA80", &[(0x342D, 0xEA80)]),
    m!("Generic", "wireless 2.4G Dongle", KB, "sonix", "36B0:2003", &[(0x36B0, 0x2003)]),
    m!("JZM", "JZM5", KB, "sonix", "362D:D107", &[(0x362D, 0xD107)]),
    // ── 行 64-68 ──
    m!("Lofree", "Flow2 84 (OE927)", KB, "lofree", "接收器 388D:0002；需 LF2-v1 固件，出厂固件无电量", &[(0x388D, 0x0002)]),
    m!("PMO / WOBKEY", "Wave 75 RGB / Aurora 80 / P75 / 80", KB, "pmo", "36B0:3002 接收器 / 36B0:3009 线缆 / 3004 / 302B / 3012", &[(0x36B0, 0x3002), (0x36B0, 0x3009), (0x36B0, 0x3004), (0x36B0, 0x302B), (0x36B0, 0x3012)]),
    m!("URX / EVO80", "Core75 / EVO80", KB, "pmo", "36B0 同族接收器；VIA custom-get 08 00 07", &[]),
    m!("Sharkoon", "Skiller SGM50W", MOUSE, "compxfeat", "接收器 260D:1125（Compx 工具）", &[(0x260D, 0x1125)]),
    m!("Zenith", "Zenith Pro", MOUSE, "compxfeat", "接收器 260D:1114 / 线缆 260D:1143", &[(0x260D, 0x1114), (0x260D, 0x1143)]),
    m!("AJAZZ", "AK992", KB, "evision", "Telink 接收器 320F:50C3；EVision 集合 FF1C:0092", &[(0x320F, 0x50C3)]),
    // ── 行 69-71 ──
    m!("ZOWIE", "EC1/EC2/EC3-CW、DW 系、U2", MOUSE, "", "2.4G 接收器；社区记录的只读厂商命令（上游未列 VID:PID）", &[]),
    m!("Royal Kludge", "MG6 Pro", KB, "rkmg", "2.4G 接收器 2E3C:00A6 / 00E6，线缆 2E3C:00A5 / 00E5（QiWang 64 字节帧）", &[(0x2E3C, 0x00A6), (0x2E3C, 0x00E6), (0x2E3C, 0x00A5), (0x2E3C, 0x00E5)]),
    m!("Royal Kludge", "M3", KB, "beiying", "2.4G 接收器 372E:1019 / 线缆 372E:102A", &[(0x372E, 0x1019), (0x372E, 0x102A)]),
    // ── 行 72-75 大厂外设 ──
    m!("ASUS ROG", "Strix Scope II 96 / Azoth / Falchion / Keris / Harpe / Gladius / Chakram / Spatha / Pugio / Pelta / Omni Receiver", COMBO, "rog", "0B05 全系；ROG HID 电量查询", &[(0x0B05, 0xFFFF)]),
    m!("ASUS ROG", "Cetra Open Wireless 耳机", BUDS, "rog", "SpeedNova 接收器 0B05:1CAC（左/右/仓）", &[(0x0B05, 0x1CAC)]),
    m!("Machenike", "L7 Arctic / L7 Mix", MOUSE, "machenike", "接收器 248A:FF4C / 线缆 248A:FF4E", &[(0x248A, 0xFF4C), (0x248A, 0xFF4E)]),
    m!("MCHOSE", "K7 V2 Ultra+ / A7 V2 Ultra+（现代协议）", MOUSE, "mhmodern", "接收器 3837:1014 / 线缆 4028，另有 1018 / 1016 / 102C / 102D", &[(0x3837, 0x1014), (0x3837, 0x4028), (0x3837, 0x1018), (0x3837, 0x1016), (0x3837, 0x102C), (0x3837, 0x102D)]),
    m!("MCHOSE", "G3 V2", MOUSE, "mcg3", "接收器 3837:4245 / 线缆 3837:418C", &[(0x3837, 0x4245), (0x3837, 0x418C)]),
    m!("MCHOSE", "L7 / L7 Pro / L7 Ultra / M7 / A7 / K7 鼠标", MOUSE, "mchose", "3837:100C / 1001 / 100B / 1014 / 4028 / 4016 / 4245 / 418C / 1018 / 1016 / 102C / 102D", &[(0x3837, 0x100C), (0x3837, 0x1001), (0x3837, 0x100B), (0x3837, 0x1014), (0x3837, 0x4028), (0x3837, 0x4016), (0x3837, 0x4245), (0x3837, 0x418C), (0x3837, 0x1018), (0x3837, 0x1016), (0x3837, 0x102C), (0x3837, 0x102D)]),
    m!("MSI", "VERSA 300 ELITE WIRELESS / CLUTCH GM31 / GM41", MOUSE, "msi", "0DB0:9E22 / 0D3C / 0D3B / 0D4C / 0D4B", &[(0x0DB0, 0x9E22), (0x0DB0, 0x0D3C), (0x0DB0, 0x0D3B), (0x0DB0, 0x0D4C), (0x0DB0, 0x0D4B)]),
    // ── 行 76-83 MCHOSE ──
    m!("MCHOSE", "L7 Ultra+", MOUSE, "mcl7u", "接收器 5253:1020；配对鼠标 3837:4016", &[(0x5253, 0x1020)]),
    m!("MCHOSE", "A5 Pro / A5 Pro Max（一代）", MOUSE, "mcha5", "接收器 2023:F013 / F015 / F018，线缆 2023:F017 / F019", &[(0x2023, 0xF013), (0x2023, 0xF015), (0x2023, 0xF018), (0x2023, 0xF017), (0x2023, 0xF019)]),
    m!("MCHOSE", "V9 Pro 2", HS, "cm55", "接收器 3837:6011；M HUB MC 帧 55 0B", &[(0x3837, 0x6011)]),
    m!("MCHOSE", "V9 Turbo+ / V9 Turbo / V9 Turbo Headset", HS, "cm55", "3837:600A / 6009 / 600D；裸查询 55 65 01", &[(0x3837, 0x600A), (0x3837, 0x6009), (0x3837, 0x600D)]),
    m!("MCHOSE", "V9 Turbo 充电座", HS, "cm55", "3837:6008（独立产品）", &[(0x3837, 0x6008)]),
    m!("MCHOSE", "V9 / V9 PRO / S9 PRO / G9 PRO / X9（一代耳机）", HS, "cm55", "接收器 291D:385D；BLK 帧 55 65 01", &[(0x291D, 0x385D)]),
    m!("AULA / MCHOSE / Redragon", "F75 / K99 V2 / G75 Pro / X75 / Horus Pro（键盘）", KB, "mhkb", "接收器 3554:FA09 / 41E4:2001；0x13 帧命令 0x4A", &[(0x3554, 0xFA09), (0x41E4, 0x2001)]),
    m!("MCHOSE", "K87（BY 布局，interface 1）", KB, "mhkb", "接收器 05AC:024F（与 SONiX 同 id，按 interface / 命令 0x05 区分）", &[]),
    m!("MCHOSE", "K87 V3", KB, "mhmodern", "接收器 3837:1015；0x0900 设备信息 / 0x4D 报告", &[(0x3837, 0x1015)]),
    m!("MCHOSE", "G75 V2 / G87 V2 / K99 V3", KB, "mhkb", "接收器 3837:3033；GLW 查询（电量在 payload 第 32 字节）", &[(0x3837, 0x3033)]),
    // ── 行 84-91 ──
    m!("AULA", "SC580 / SC580X", MOUSE, "aula", "线缆 088D:062E / 接收器 089D:062F；命令 0x30", &[(0x088D, 0x062E), (0x089D, 0x062F)]),
    m!("AULA", "HERO 68 Air", KB, "hero68", "8K 无线接收器 372E:106C；FF60 命令 0x87", &[(0x372E, 0x106C)]),
    m!("AULA", "A7Pro 耳机", HS, "cm55", "接收器 38A6:0001", &[(0x38A6, 0x0001)]),
    m!("EWEADN", "S9 Pro / Ultra / Max / Ultra+", MOUSE, "beiying", "接收器 372E:1026 / 1033 / 103D / 1055，线缆 372E:1029 / 1027 / 105E / 108D", &[(0x372E, 0x1026), (0x372E, 0x1033), (0x372E, 0x103D), (0x372E, 0x1055), (0x372E, 0x1029), (0x372E, 0x1027), (0x372E, 0x105E), (0x372E, 0x108D)]),
    m!("Rapoo", "VT3 Max Gen 2 / VT9 Gen 2 / VT3 Pro / VT1 Pro Max / VT9 Pro", MOUSE, "rapoo", "Nordic 54L 状态接口 24AE:1417 / 4617", &[(0x24AE, 0x1417), (0x24AE, 0x4617)]),
    m!("Motospeed / Delux / AJAZZ", "X6 / M900 Pro / M800 Pro / AJ179 系 / AJ139 V2 MC", MOUSE, "xenta", "A8A5:2255 接收器 / A8A4:2255 线缆；Xenta 模型 30 / 50", &[(0xA8A5, 0x2255), (0xA8A4, 0x2255)]),
    m!("Incott", "G23 Pro / G23 V2 / G24", MOUSE, "incott", "接收器 093A:522C / 线缆 093A:622C", &[(0x093A, 0x522C), (0x093A, 0x622C)]),
    m!("Attack Shark / AJAZZ / MSI", "R3 / AJ179 Pro / K86 / X82 PRO HE / AJ159 APEX 8K 底座（Rongyuan 81 型号）", KB, "royuan", "3151:402D / 3151:5007", &[(0x3151, 0x402D), (0x3151, 0x5007)]),
    m!("Attack Shark / IO Nova", "X6 / R1 / X11 / X3 Max / V3 Pro / V6 / X8 Pro / IO Nova SE", MOUSE, "xenta", "Xenta 接收器 1D57:FA60 / 1D57:FA61", &[(0x1D57, 0xFA60), (0x1D57, 0xFA61)]),
    m!("Attack Shark / AJAZZ", "X98 / AK820 Max Plus（Semico 1A2C）", KB, "sonix", "接收器 1A2C:8FFF，线缆 1A2C:A034 / A036", &[(0x1A2C, 0x8FFF), (0x1A2C, 0xA034), (0x1A2C, 0xA036)]),
    // ── 行 92-98 ──
    m!("Wraith", "W1 / W1 Freestyle", MOUSE, "incott", "093A:522C / 622C（与 Incott 同 id，按型号代码区分）", &[]),
    m!("Fantech", "Helios Go XD5 / Raigor III / Raigor II WG10", MOUSE, "compxfeat", "25A7:FA7B 有线 / FA7C 接收器；1EA7:0066 / 1EA7:0064", &[(0x25A7, 0xFA7B), (0x25A7, 0xFA7C), (0x1EA7, 0x0066), (0x1EA7, 0x0064)]),
    m!("Solakaka", "SM809 Pro（ELAN 控制器）", MOUSE, "solakaka", "接收器 04F3:026F / 线缆 04F3:026E", &[(0x04F3, 0x026F), (0x04F3, 0x026E)]),
    m!("Sony", "DualShock 4 / DualSense / DualSense Edge / INZONE H9·H7 / INZONE Buds", PAD, "sony", "054C:0E53 接收器等；USB / 蓝牙 / 无线适配器", &[(0x054C, 0x0E53)]),
    m!("Fractal Design", "Scape 耳机", HS, "", "2.4G 接收器或 USB-C 线缆（上游未列 VID:PID）", &[]),
    m!("Jabra", "GN Protocol 全系（Evolve2 / Evolve3 等）", HS, "gn", "0B0E 全系，Jabra Link 接收器 0B0E:2E51", &[(0x0B0E, 0x2E51), (0x0B0E, 0xFFFF)]),
    m!("Flydigi", "Vader 5 Pro 黑武士 5 Pro / Apex 5", PAD, "flydigi", "37D7:2401 / 37D7:2501", &[(0x37D7, 0x2401), (0x37D7, 0x2501)]),
    // ── 行 99-103 手柄 ──
    m!("GameSir", "Nova Lite / Nova 2 / G7 Pro / Cyclone 2 / Cyclone 3 / Nova Vision / T3XS / N3S", PAD, "gamesir", "3537:1015 / 105E / 1141 / 10BD / 105A / 10BE / 10ED / 10EF / 10E8 / 10E9", &[(0x3537, 0x1015), (0x3537, 0x105E), (0x3537, 0x1141), (0x3537, 0x10BD), (0x3537, 0x105A), (0x3537, 0x10BE), (0x3537, 0x10ED), (0x3537, 0x10EF), (0x3537, 0x10E8), (0x3537, 0x10E9)]),
    m!("GameSir", "Super Nova / NovaPro / Tarantula Pro（SAPJoy）", PAD, "sapjoy", "接收器 3537:103E / 线缆 3537:100E / 3537:1050", &[(0x3537, 0x103E), (0x3537, 0x100E), (0x3537, 0x1050)]),
    m!("8BitDo", "Ultimate / Ultimate 2C / Pro 3 / Pro 2 / SN30 / SF30 / Retro 87 键盘", PAD, "bitdo", "2DC8:310B / 6012 / 202E / 2028 / 2072", &[(0x2DC8, 0x310B), (0x2DC8, 0x6012), (0x2DC8, 0x202E), (0x2DC8, 0x2028), (0x2DC8, 0x2072)]),
    m!("BEITONG", "KP20 / KP40D", PAD, "beitong", "接收器 20BC:5128 / 20BC:515C（XInput）", &[(0x20BC, 0x5128), (0x20BC, 0x515C)]),
    m!("BigBigWon", "Armor X Pro", PAD, "", "2.4G 接收器（上游未列 VID:PID）", &[]),
    // ── 行 104-110 蓝牙音频 ──
    m!("Samsung", "Galaxy Buds / Buds+ / Buds Live / Buds Pro / Buds2 / Buds2 Pro / Buds FE / Buds Core / Buds3", BUDS, "ble", "蓝牙 BLE（本项目暂无蓝牙栈）", &[]),
    m!("Nothing / CMF", "Ear (3a) / Ear (a) / Ear (2) / Ear / CMF Buds", BUDS, "ble", "蓝牙 BLE（本项目暂无蓝牙栈）", &[]),
    m!("Sony", "WH-1000XM3 / XM4 / XM5 / WF-1000XM3 / XM4 / XM5 / WF-C510 / WH-CH720N / LinkBuds", HS, "ble", "蓝牙（Headphones Connect 系，本项目暂无蓝牙栈）", &[]),
    m!("Akko", "Air 01 / V9 Dash Pro / Dash V9 Ultra", KB, "akko", "3151:5006 / 38EE:000C / 38EE:000F", &[(0x3151, 0x5006), (0x38EE, 0x000C), (0x38EE, 0x000F)]),
    m!("Anker Soundcore", "Life Q20/Q30/Q35、Space Q45/One/A40、Liberty 2/3/4 NC/4 Pro/5、Sport X10/X20、AeroFit", HS, "ble", "蓝牙 BLE（本项目暂无蓝牙栈）", &[]),
    m!("MOONDROP", "GM01 Pro", HS, "cm55", "接收器 35D8:0133；走线缆时显示充电", &[(0x35D8, 0x0133)]),
    m!("VGN", "OMNISOUND（ZHOUTING）", HS, "cm55", "接收器 372E:10BB", &[(0x372E, 0x10BB)]),
    // ── 行 111-124 ──
    m!("JBL", "Quantum 350 / 360 / 520 / 610 / 650 / 650X / 810 / 850 / 910 / 950 / 950X", HS, "jbl", "0ECB:205C / 2069 / 206B / 2088 / 2115", &[(0x0ECB, 0x205C), (0x0ECB, 0x2069), (0x0ECB, 0x206B), (0x0ECB, 0x2088), (0x0ECB, 0x2115)]),
    m!("Xbox", "Xbox 无线适配器 / USB / 蓝牙手柄，以及插在手柄上的耳机", PAD, "xbox", "045E 全系（GIP 协议未实现）", &[(0x045E, 0xFFFF)]),
    m!("Switch Pro 兼容手柄", "057E:2009 手柄", PAD, "switchpro", "057E:2009", &[(0x057E, 0x2009)]),
    m!("Apple AirPods / Beats", "AirPods Max / Pro 3 / Pro 1-2 / AirPods 1-3 / Beats 全系 / Beats Pill", BUDS, "ble", "蓝牙 BLE（004C 全系）", &[(0x004C, 0xFFFF)]),
    m!("Android 手机（Phone Link）", "任意已与 Phone Link 连接的手机", OTHER, "phonelink", "Wi-Fi / 蓝牙；需 Phone Link", &[]),
    m!("DEXP", "GS Flare", MOUSE, "dexp", "接收器 32C2:0027", &[(0x32C2, 0x0027)]),
    m!("Darmoshark", "M3 / M3S", MOUSE, "darmoshark", "Telink 接收器 248A:FF30 / FF31", &[(0x248A, 0xFF30), (0x248A, 0xFF31)]),
    m!("Darmoshark", "M3S Pro", MOUSE, "nordic52", "Nordic 1K 接收器 1915:0723", &[(0x1915, 0x0723)]),
    m!("WAIZOWL", "OGM Wireless", MOUSE, "nordic52", "接收器 1915:0727", &[(0x1915, 0x0727)]),
    m!("Alienware", "AW920H", HS, "alienware", "接收器 413C:A515", &[(0x413C, 0xA515)]),
    m!("Niceboy", "MW400", MOUSE, "niceboy", "接收器 248A:FA02", &[(0x248A, 0xFA02)]),
    m!("蓝牙设备（通用）", "任何在 Windows 设置里显示电量的蓝牙设备", OTHER, "ble", "本项目暂无蓝牙栈", &[]),
    m!("Generic HID", "支持标准 HID Battery Strength 的设备", OTHER, "hidusage", "Usage 0x06:0x20", &[]),
    m!("HeadsetControl", "HeadsetControl 支持的全部耳机", HS, "hsc", "本项目未移植 HeadsetControl", &[]),
    m!("MAONO", "PD200W", HS, "maono", "接收器 352F:040E", &[(0x352F, 0x040E)]),
];
