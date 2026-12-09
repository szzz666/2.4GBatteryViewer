import { Button, EmptyState } from "@heroui/react";
import { CheckIcon } from "@heroicons/react/24/outline";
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
          // 用 Button 而不是 CheckboxField：RAC 的 CheckboxField 在抽屉里点不动
          // （onChange 不触发），整行 Button + 自绘勾选框最可靠，点击整行都生效。
          <Button
            key={d.device.key}
            variant="ghost"
            aria-pressed={on}
            aria-label={d.device.name}
            onPress={() => toggle(d.device.key, !on)}
            className={
              "flex h-auto w-full items-center justify-between gap-2 rounded-lg border px-2.5 py-1.5 shadow-none " +
              (on ? "border-accent/60 bg-accent/10" : "border-border/60 bg-transparent")
            }
          >
            <span className="flex min-w-0 items-center gap-2">
              <span
                className={
                  "grid size-4 shrink-0 place-items-center rounded-[5px] border " +
                  (on ? "border-accent bg-accent text-white" : "border-border bg-transparent")
                }
              >
                {on && <CheckIcon className="size-3" />}
              </span>
              <span className="truncate text-xs text-foreground" title={d.device.name}>
                {d.device.name}
              </span>
            </span>
            <span className="shrink-0 text-[11px] text-muted">
              {pct == null ? "—" : `${pct}%`}
            </span>
          </Button>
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
          <Button
            size="sm"
            variant="ghost"
            className="h-6 min-w-0 px-1 text-[11px] text-accent"
            onPress={() => onChange([])}
          >
            {invert ? "全部显示" : "恢复自动"}
          </Button>
        )}
      </div>
    </div>
  );
}
