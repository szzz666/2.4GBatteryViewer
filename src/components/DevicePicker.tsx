import { Checkbox, EmptyState } from "@heroui/react";
import type { DeviceSnapshot } from "../types";

interface Props {
  devices: DeviceSnapshot[];
  selected: string[];
  onChange: (keys: string[]) => void;
  emptyHint?: string;
  /** 反选模式：勾选表示"排除"（用于隐藏设备） */
  invert?: boolean;
}

/** 多选“显示哪些设备”，空选 = 自动显示所有能读到电量的设备 */
export function DevicePicker({ devices, selected, onChange, emptyHint, invert }: Props) {
  const toggle = (key: string, on: boolean) => {
    onChange(on ? [...selected, key] : selected.filter((k) => k !== key));
  };

  if (devices.length === 0) {
    return (
      <EmptyState className="py-6 text-center text-xs text-muted">
        暂未检测到设备
      </EmptyState>
    );
  }

  return (
    <div className="mt-2 flex flex-col gap-1.5">
      {devices.map((d) => {
        const on = selected.includes(d.device.key);
        const pct = d.reading?.percent;
        return (
          <label
            key={d.device.key}
            className="flex cursor-pointer items-center justify-between gap-2 rounded-lg border border-border/60 px-2.5 py-1.5 transition-colors data-[on=true]:border-accent/60 data-[on=true]:bg-accent/10"
            data-on={on}
          >
            <span className="flex min-w-0 items-center gap-2">
              <Checkbox isSelected={on} onChange={(v) => toggle(d.device.key, Boolean(v))}>
                <Checkbox.Content>
                  <Checkbox.Control className="rounded-md border border-border">
                    <Checkbox.Indicator />
                  </Checkbox.Control>
                </Checkbox.Content>
              </Checkbox>
              <span className="truncate text-xs text-foreground" title={d.device.name}>
                {d.device.name}
              </span>
            </span>
            <span className="shrink-0 text-[11px] text-muted">
              {pct == null ? "—" : `${pct}%`}
            </span>
          </label>
        );
      })}
      <div className="flex items-center justify-between gap-2">
        <span className="text-[11px] text-muted">
          {selected.length === 0
            ? emptyHint ?? (invert ? "全部显示" : "未勾选 = 自动显示所有读得到电量的设备")
            : invert
              ? `已隐藏 ${selected.length} 台`
              : `已选 ${selected.length} 台`}
        </span>
        {selected.length > 0 && (
          <button
            type="button"
            className="text-[11px] font-medium text-accent hover:underline"
            onClick={() => onChange([])}
          >
            {invert ? "全部显示" : "恢复自动"}
          </button>
        )}
      </div>
    </div>
  );
}
