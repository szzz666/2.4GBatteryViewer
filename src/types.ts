export type BatteryState = "discharging" | "charging" | "full" | "unknown";

export interface HidInterface {
  path: string;
  vendorId: number;
  productId: number;
  manufacturer: string | null;
  product: string | null;
  serial: string | null;
  usagePage: number;
  usage: number;
  interfaceNumber: number;
  inputLen: number;
  outputLen: number;
  featureLen: number;
  reportIds: number[];
  instanceId: string | null;
  busReportedDesc: string | null;
}

export interface DeviceInfo {
  key: string;
  vendorId: number;
  productId: number;
  name: string;
  manufacturer: string | null;
  kind: string;
  interfaces: HidInterface[];
}

export interface Reading {
  key: string;
  percent: number | null;
  state: BatteryState;
  voltageMv: number | null;
  source: string;
  protocol: string;
  note: string | null;
  updatedAt: number;
  latencyMs: number;
}

export interface DeviceSnapshot {
  device: DeviceInfo;
  reading: Reading | null;
  /** 被用户在设置里隐藏（仍会出现在列表里，方便恢复） */
  hidden: boolean;
}

export interface SnapshotEvent {
  devices: DeviceSnapshot[];
  scanning: boolean;
  refreshedAt: number;
  refreshMs: number;
}

export interface AppSettings {
  refreshMs: number;
  autostart: boolean;
  floatVisible: boolean;
  floatX: number;
  floatY: number;
  floatLocked: boolean;
  theme: string;
  overrides: Record<string, string>;
  hidden: string[];
  /** 用户自定义的设备名：deviceKey -> 名称（空/缺失 = 用系统识别到的名字） */
  aliases: Record<string, string>;
  warnPercent: number;
  // 任务栏
  taskbarEnabled: boolean;
  taskbarWidth: number;
  taskbarDevices: string[];
  taskbarSize: string;
  /** 任务栏药丸样式：1=胶囊 2=纯文字 3=实心卡片 4=极简 */
  taskbarStyle: number;
  /** 主面板窗口几何（物理像素；panelX/Y = -1 表示未记录） */
  panelX: number;
  panelY: number;
  panelW: number;
  panelH: number;
  // 悬浮框
  floatZoom: number;
  floatOpacity: number;
  floatDevices: string[];
  /** 悬浮框样式：1=胶囊 2=纯文字 3=实心卡片 4=极简 */
  floatStyle: number;
}

export interface ProtocolMeta {
  id: string;
  name: string;
  description: string;
}

export interface FeatureResult {
  ok: boolean;
  data: number[];
  error: string | null;
  elapsedMs: number;
}

export interface ProbeResult {
  ok: boolean;
  sent: number[];
  received: number[][];
  error: string | null;
  elapsedMs: number;
}

export interface ReportIdProbe {
  reportId: number;
  featureLen: number;
  nonZero: boolean;
  data: number[];
}

export interface ProtocolTry {
  protocol: string;
  name: string;
  ok: boolean;
  percent: number | null;
  state: BatteryState;
  voltageMv: number | null;
  detail: string;
  raw: string[];
  elapsedMs: number;
}