/** 主题与电量配色：不依赖任何组件库，HeroUI 用 .dark 类切换深浅色 */

/** 把 theme 设置（auto/dark/light）解析成最终的深浅色 */
export function resolveDark(theme: string): boolean {
  if (theme === "dark") return true;
  if (theme === "light") return false;
  return (
    typeof window !== "undefined" && window.matchMedia("(prefers-color-scheme: dark)").matches
  );
}

/** 电量等级对应的主色（用于自定义进度条 / 大号百分比文字） */
export function levelColor(percent: number | null): string {
  if (percent == null) return "#9ca3af";
  if (percent <= 15) return "#f87171";
  if (percent <= 35) return "#fbbf24";
  if (percent <= 65) return "#4f9cf9";
  return "#34d399";
}

/** HeroUI 语义色名（Chip / ProgressBar 用） */
export function levelTone(percent: number | null): "danger" | "warning" | "accent" | "success" | "default" {
  if (percent == null) return "default";
  if (percent <= 15) return "danger";
  if (percent <= 35) return "warning";
  if (percent <= 65) return "accent";
  return "success";
}

/**
 * 悬浮框这类"半透明底 + 自己一层背景"的界面用的语义色：
 * 浅色底上要用更深的色，否则黄/绿在白底上看不清。
 */
export function levelColorFor(percent: number | null, light: boolean): string {
  if (percent == null) return light ? "#6b7280" : "#9ca3af";
  if (percent <= 15) return light ? "#dc2626" : "#f87171";
  if (percent <= 35) return light ? "#d97706" : "#fbbf24";
  if (percent <= 65) return light ? "#2563eb" : "#4f9cf9";
  return light ? "#059669" : "#34d399";
}
