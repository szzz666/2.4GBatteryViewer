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
