import { BoltIcon } from "@heroicons/react/24/outline";
import { deviceIcon } from "../icons";
import { BatteryGlyph } from "./BatteryGlyph";
import type { ChipTokens } from "../views/displayStyle";

interface Props {
  tokens: ChipTokens;
  kind: string;
  name: string;
  percent: number | null;
  /** 电量语义色（已按深浅模式取好） */
  color: string;
  scale: number;
  boltColor: string;
  charging?: boolean;
}

/** 单个设备的小胶囊：图标 + 名称 + 电池 + 百分比（按样式决定显示哪几项） */
export function DeviceChip({
  tokens,
  kind,
  name,
  percent,
  color,
  scale,
  boltColor,
  charging,
}: Props) {
  return (
    <span
      style={{
        height: 22 * scale,
        display: "inline-flex",
        alignItems: "center",
        gap: 4 * scale,
        padding: `0 ${tokens.chipPadR * scale}px 0 ${tokens.chipPadL * scale}px`,
        borderRadius: tokens.chipRadius,
        background: tokens.chipBg,
        border: `1px solid ${tokens.chipBorder}`,
        color: tokens.fg,
        textShadow: tokens.textShadow,
        flex: "none",
      }}
    >
      <span
        style={{
          width: 14 * scale,
          height: 14 * scale,
          display: "grid",
          placeItems: "center",
          color: tokens.muted,
          flex: "none",
        }}
      >
        {deviceIcon(kind, "size-full")}
      </span>
      {tokens.showName && (
        <span
          style={{
            maxWidth: 140 * scale,
            overflow: "hidden",
            textOverflow: "ellipsis",
            fontSize: 12 * scale,
            color: tokens.muted,
          }}
        >
          {name}
        </span>
      )}
      {tokens.showBattery && <BatteryGlyph percent={percent} color={color} scale={scale} />}
      <span style={{ fontWeight: 700, color, fontSize: 13 * scale, lineHeight: 1 }}>
        {percent == null ? "—" : percent}
        {percent == null ? "" : (
          <small style={{ fontSize: 9 * scale, fontWeight: 600, opacity: 0.8, marginLeft: 0.5 }}>
            %
          </small>
        )}
      </span>
      {charging && <BoltIcon style={{ width: 10 * scale, color: boltColor, flex: "none" }} />}
    </span>
  );
}
