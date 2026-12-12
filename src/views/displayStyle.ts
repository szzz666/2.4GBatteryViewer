/**
 * 任务栏药丸 / 悬浮框的 4 套外观 + 深浅两套配色。
 * 任务栏跟随"系统任务栏主题"，悬浮框跟随应用主题，两者都走这里的同一套色板。
 */
export type DisplayStyle = 1 | 2 | 3 | 4;

export const STYLE_OPTIONS: { value: DisplayStyle; label: string; hint: string }[] = [
  { value: 1, label: "胶囊", hint: "半透明圆角胶囊（默认）" },
  { value: 2, label: "纯文字", hint: "无底色，只有文字" },
  { value: 3, label: "实心卡片", hint: "高对比实心底色，最清晰" },
  { value: 4, label: "极简", hint: "只显示图标和电量" },
];

export interface ChipTokens {
  chipBg: string;
  chipBorder: string;
  chipRadius: number;
  chipPadL: number;
  chipPadR: number;
  fg: string;
  muted: string;
  textShadow: string;
  showName: boolean;
  showBattery: boolean;
}

/** 单个设备"胶囊"的配色（深浅各一套） */
export function chipTokens(style: DisplayStyle, light: boolean): ChipTokens {
  const fg = light ? "#1b2430" : "#eef2f8";
  const muted = light ? "rgba(27,36,48,0.6)" : "rgba(238,242,248,0.62)";
  switch (style) {
    case 2: // 纯文字：无底、无边框，靠文字投影保证在任务栏上可读
      return {
        chipBg: "transparent",
        chipBorder: "transparent",
        chipRadius: 0,
        chipPadL: 2,
        chipPadR: 2,
        fg,
        muted,
        textShadow: light ? "0 1px 2px rgba(255,255,255,0.75)" : "0 1px 2px rgba(0,0,0,0.55)",
        showName: true,
        showBattery: false,
      };
    case 3: // 实心卡片
      return {
        chipBg: light ? "rgba(255,255,255,0.95)" : "rgba(30,34,43,0.96)",
        chipBorder: light ? "rgba(15,23,42,0.14)" : "rgba(255,255,255,0.14)",
        chipRadius: 7,
        chipPadL: 7,
        chipPadR: 9,
        fg: light ? "#0f172a" : "#f1f5f9",
        muted: light ? "rgba(15,23,42,0.66)" : "rgba(241,245,249,0.66)",
        textShadow: "none",
        showName: true,
        showBattery: true,
      };
    case 4: // 极简：胶囊底，但只留图标 + 电量
      return {
        chipBg: light ? "rgba(0,0,0,0.055)" : "rgba(255,255,255,0.075)",
        chipBorder: light ? "rgba(0,0,0,0.07)" : "rgba(255,255,255,0.085)",
        chipRadius: 999,
        chipPadL: 6,
        chipPadR: 7,
        fg,
        muted,
        textShadow: "none",
        showName: false,
        showBattery: false,
      };
    case 1:
    default:
      return {
        chipBg: light ? "rgba(0,0,0,0.055)" : "rgba(255,255,255,0.075)",
        chipBorder: light ? "rgba(0,0,0,0.07)" : "rgba(255,255,255,0.085)",
        chipRadius: 999,
        chipPadL: 6,
        chipPadR: 8,
        fg,
        muted,
        textShadow: "none",
        showName: true,
        showBattery: true,
      };
  }
}

export interface ContainerTokens {
  bg: string;
  border: string;
  shadow: string;
  blur: string;
}

/** 悬浮框容器（任务栏药丸永远是透明底，不用这个） */
export function floatContainer(
  style: DisplayStyle,
  light: boolean,
  opacity: number,
): ContainerTokens {
  if (style === 2) {
    // 纯文字：整个框不要底色
    return { bg: "transparent", border: "transparent", shadow: "none", blur: "none" };
  }
  if (style === 3) {
    // 实心卡片：不透明度设置基本失效，保证高对比
    const a = Math.max(opacity, 0.95);
    return {
      bg: light ? `rgba(255,255,255,${a})` : `rgba(24,27,34,${a})`,
      border: light ? "rgba(15,23,42,0.16)" : "rgba(255,255,255,0.16)",
      shadow: light ? "0 10px 28px rgba(15,23,42,0.22)" : "0 10px 28px rgba(0,0,0,0.5)",
      blur: "none",
    };
  }
  return {
    bg: light ? `rgba(255,255,255,${opacity})` : `rgba(22,25,32,${opacity})`,
    border: light ? "rgba(15,23,42,0.10)" : "rgba(255,255,255,0.10)",
    shadow: light ? "0 8px 24px rgba(15,23,42,0.14)" : "0 8px 24px rgba(0,0,0,0.35)",
    blur: "blur(16px) saturate(1.3)",
  };
}

/** 把任意数字收敛到 1~4 的样式编号 */
export function normalizeStyle(v: number | undefined | null): DisplayStyle {
  const n = Math.round(Number(v));
  return n >= 1 && n <= 4 ? (n as DisplayStyle) : 1;
}
