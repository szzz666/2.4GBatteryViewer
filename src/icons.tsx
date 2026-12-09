import {
  BoltIcon,
  ComputerDesktopIcon,
  CursorArrowRaysIcon,
  DeviceTabletIcon,
  MusicalNoteIcon,
  QuestionMarkCircleIcon,
  RectangleGroupIcon,
  SignalIcon,
  SpeakerWaveIcon,
} from "@heroicons/react/24/outline";
import type { ReactNode } from "react";

/**
 * 设备类型图标 —— 全部来自 @heroicons/react（HeroUI 官方示例的图标集），不用 emoji / 自绘 SVG。
 * 鼠标：CursorArrowRays；键盘：ComputerDesktop；一体机：RectangleGroup；耳机：MusicalNote；
 * 接收器：Signal；手柄：DeviceTablet；蓝牙耳塞：SpeakerWave；充电/低电量角标：Bolt。
 */
export function deviceIcon(kind: string, className = "size-4"): ReactNode {
  const props = { className };
  switch (kind) {
    case "mouse":
      return <CursorArrowRaysIcon {...props} />;
    case "keyboard":
      return <ComputerDesktopIcon {...props} />;
    case "combo":
      return <RectangleGroupIcon {...props} />;
    case "headset":
      return <MusicalNoteIcon {...props} />;
    case "receiver":
      return <SignalIcon {...props} />;
    case "controller":
      return <DeviceTabletIcon {...props} />;
    case "earbuds":
      return <SpeakerWaveIcon {...props} />;
    default:
      return <QuestionMarkCircleIcon {...props} />;
  }
}

/** 小闪电图标（充电 / 低电量提示共用） */
export function Bolt({ className = "size-3.5" }: { className?: string }): ReactNode {
  return <BoltIcon className={className} />;
}
