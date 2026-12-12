/** 迷你电池图标：外框跟随文字颜色，内部按电量填充语义色 */
export function BatteryGlyph({
  percent,
  color,
  scale = 1,
}: {
  percent: number | null;
  color: string;
  scale?: number;
}) {
  const w = 18 * scale;
  const h = 10 * scale;
  const fill = percent == null ? 0 : Math.max(0.08, percent / 100);
  return (
    <svg
      width={w}
      height={h}
      viewBox="0 0 18 10"
      style={{ flex: "none", display: "block" }}
      aria-hidden="true"
    >
      <rect
        x="0.6"
        y="0.6"
        width="14.4"
        height="8.8"
        rx="2.2"
        fill="none"
        stroke="currentColor"
        strokeOpacity="0.5"
        strokeWidth="1.2"
      />
      <rect x="15.6" y="3.2" width="1.8" height="3.6" rx="0.9" fill="currentColor" fillOpacity="0.5" />
      {percent != null && (
        <rect
          x="2.1"
          y="2.1"
          width={Math.max(1, 11.4 * fill)}
          height="5.8"
          rx="1.1"
          fill={color}
        />
      )}
    </svg>
  );
}
