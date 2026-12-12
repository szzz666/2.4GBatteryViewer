import { useState } from "react";
import { Button, EmptyState } from "@heroui/react";
import { CheckIcon, PencilSquareIcon, XMarkIcon } from "@heroicons/react/24/outline";
import type { DeviceSnapshot } from "../types";

interface Props {
  devices: DeviceSnapshot[];
  selected: string[];
  onChange: (keys: string[]) => void;
  emptyHint?: string;
  /** 反选模式：勾选表示"排除"（用于隐藏设备） */
  invert?: boolean;
  /** 自定义名称：deviceKey -> 名称 */
  aliases?: Record<string, string>;
  /** 重命名回调；传空字符串表示恢复系统识别到的原名 */
  onRename?: (key: string, name: string) => void;
}

/** 多选“显示哪些设备”，空选 = 自动显示所有能读到电量的设备 */
export function DevicePicker({
  devices,
  selected,
  onChange,
  emptyHint,
  invert,
  aliases,
  onRename,
}: Props) {
  const [editing, setEditing] = useState<string | null>(null);
  const [draft, setDraft] = useState("");

  const toggle = (key: string, on: boolean) => {
    onChange(on ? [...selected, key] : selected.filter((k) => k !== key));
  };

  const startEdit = (key: string, name: string) => {
    setEditing(key);
    setDraft(aliases?.[key] ?? name);
  };

  const commit = (key: string) => {
    setEditing(null);
    onRename?.(key, draft.trim());
  };

  const cancel = () => setEditing(null);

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
        const key = d.device.key;
        const on = selected.includes(key);
        const pct = d.reading?.percent;

        if (editing === key) {
          return (
            <div
              key={key}
              data-slot="rename-row"
              className="flex items-center gap-1 rounded-lg border border-accent/60 bg-accent/5 px-2 py-1"
            >
              <input
                autoFocus
                data-slot="rename-input"
                aria-label="设备名称"
                value={draft}
                maxLength={40}
                placeholder={d.device.name}
                onChange={(e) => setDraft(e.target.value)}
                onFocus={(e) => e.currentTarget.select()}
                onKeyDown={(e) => {
                  if (e.key === "Enter") commit(key);
                  if (e.key === "Escape") cancel();
                }}
                className="min-w-0 flex-1 bg-transparent text-xs text-foreground outline-none"
              />
              <Button
                isIconOnly
                size="sm"
                variant="primary"
                aria-label="保存名称"
                className="size-6 min-w-0"
                onPress={() => commit(key)}
              >
                <CheckIcon className="size-3.5" />
              </Button>
              <Button
                isIconOnly
                size="sm"
                variant="ghost"
                aria-label="取消"
                className="size-6 min-w-0"
                onPress={cancel}
              >
                <XMarkIcon className="size-3.5" />
              </Button>
            </div>
          );
        }

        return (
          <div key={key} className="flex items-stretch gap-1">
            {/* 用 Button 而不是 CheckboxField：RAC 的 CheckboxField 在抽屉里点不动，
                整行 Button + 自绘勾选框最可靠，点击整行都生效。 */}
            <Button
              variant="ghost"
              aria-pressed={on}
              aria-label={d.device.name}
              onPress={() => toggle(key, !on)}
              className={
                "flex h-auto min-w-0 flex-1 items-center justify-between gap-2 rounded-lg border px-2.5 py-1.5 shadow-none " +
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
            {onRename && (
              <Button
                isIconOnly
                size="sm"
                variant="ghost"
                aria-label={`重命名 ${d.device.name}`}
                className="size-auto min-w-0 rounded-lg border border-border/60 px-1.5"
                onPress={() => startEdit(key, d.device.name)}
              >
                <PencilSquareIcon className="size-3.5 text-muted" />
              </Button>
            )}
          </div>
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
