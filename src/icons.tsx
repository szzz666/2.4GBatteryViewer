import { BoltIcon } from "@heroicons/react/24/outline";
import type { ReactNode } from "react";
import marks from "./deviceIcons.json";

/**
 * 设备类型图标 —— 自绘 SVG（24×24，1.5px 圆头描边，和 Heroicons outline 同一套笔触），
 * 不用 emoji、不用 Heroicons 里含义不贴切的替代品。
 * 图形数据放在 deviceIcons.json，图标预览页与这里共用同一份。
 */
const MARKS = marks as Record<string, string>;

export function deviceIcon(kind: string, className = "size-4"): ReactNode {
  const inner = MARKS[kind] ?? MARKS.other;
  return (
    <svg
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={1.5}
      strokeLinecap="round"
      strokeLinejoin="round"
      className={className}
      aria-hidden="true"
      dangerouslySetInnerHTML={{ __html: inner }}
    />
  );
}

/** 小闪电图标（充电 / 低电量提示共用） */
export function Bolt({ className = "size-3.5" }: { className?: string }): ReactNode {
  return <BoltIcon className={className} />;
}
