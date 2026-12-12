import { useEffect, useRef, useState } from "react";
import { Button, Card, Chip, ProgressBar } from "@heroui/react";
import { CheckIcon, PencilSquareIcon, XMarkIcon } from "@heroicons/react/24/outline";
import type { DeviceSnapshot } from "../types";
import { levelColor, levelTone } from "../theme";
import { Bolt, deviceIcon } from "../icons";

const STATE_LABEL: Record<string, string> = {
  charging: "充电中",
  full: "已充满",
  discharging: "放电中",
  unknown: "状态未知",
};

function timeAgo(ts: number): string {
  if (!ts) return "尚未读取";
  const diff = Math.max(0, Date.now() - ts);
  if (diff < 2000) return "刚刚";
  if (diff < 60_000) return `${Math.round(diff / 1000)} 秒前`;
  if (diff < 3_600_000) return `${Math.round(diff / 60_000)} 分钟前`;
  return `${Math.round(diff / 3_600_000)} 小时前`;
}

interface Props {
  snap: DeviceSnapshot;
  onOpenDebug?: () => void;
  /** 重命名；传空字符串表示恢复系统识别到的原名 */
  onRename?: (key: string, name: string) => void;
}

export function BatteryCard({ snap, onOpenDebug, onRename }: Props) {
  const { device, reading } = snap;
  const percent = reading?.percent ?? null;
  const state = reading?.state ?? "unknown";
  const color = levelColor(percent);
  const tone = levelTone(percent);

  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");
  const inputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    if (editing) inputRef.current?.select();
  }, [editing]);

  const startEdit = () => {
    setDraft(device.name);
    setEditing(true);
  };

  const commit = () => {
    setEditing(false);
    onRename?.(device.key, draft.trim());
  };

  return (
    <Card className="mb-3 gap-0 border border-border/60 bg-surface px-3.5 py-3 shadow-none backdrop-blur">
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 flex-1 items-start gap-2.5">
          <span
            className="grid size-9 shrink-0 place-items-center rounded-[10px]"
            style={{ background: color + "22", color }}
          >
            {deviceIcon(device.kind)}
          </span>
          <div className="min-w-0 flex-1">
            {editing ? (
              <div className="flex items-center gap-1" data-slot="rename-row">
                <input
                  ref={inputRef}
                  data-slot="rename-input"
                  aria-label="设备名称"
                  value={draft}
                  maxLength={40}
                  placeholder={device.name}
                  onChange={(e) => setDraft(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") commit();
                    if (e.key === "Escape") setEditing(false);
                  }}
                  className="min-w-0 flex-1 rounded-md border border-accent/60 bg-transparent px-1.5 py-0.5 text-sm font-semibold text-foreground outline-none"
                />
                <Button
                  isIconOnly
                  size="sm"
                  variant="primary"
                  aria-label="保存名称"
                  className="size-6 min-w-0"
                  onPress={commit}
                >
                  <CheckIcon className="size-3.5" />
                </Button>
                <Button
                  isIconOnly
                  size="sm"
                  variant="ghost"
                  aria-label="取消"
                  className="size-6 min-w-0"
                  onPress={() => setEditing(false)}
                >
                  <XMarkIcon className="size-3.5" />
                </Button>
              </div>
            ) : (
              <div className="flex min-w-0 items-center gap-1">
                <span className="truncate text-sm font-semibold text-foreground">{device.name}</span>
                {onRename && (
                  <Button
                    isIconOnly
                    size="sm"
                    variant="ghost"
                    aria-label={`重命名 ${device.name}`}
                    className="size-5 min-w-0 shrink-0 opacity-60 hover:opacity-100"
                    onPress={startEdit}
                  >
                    <PencilSquareIcon className="size-3.5" />
                  </Button>
                )}
              </div>
            )}
            <div className="truncate text-[11px] text-muted">
              {device.manufacturer ? `${device.manufacturer} · ` : ""}
              {device.vendorId.toString(16).toUpperCase().padStart(4, "0")}:
              {device.productId.toString(16).toUpperCase().padStart(4, "0")}
            </div>
          </div>
        </div>
        <div className="flex shrink-0 items-center gap-1">
          {state === "charging" && (
            <Chip size="sm" color="accent" variant="soft">
              <Bolt /> 充电中
            </Chip>
          )}
          {state === "full" && (
            <Chip size="sm" color="success" variant="soft">
              已充满
            </Chip>
          )}
        </div>
      </div>

      {percent == null ? (
        <div className="mt-3">
          <div className="flex items-center gap-1.5">
            <Chip size="sm" color="warning" variant="soft">
              未读取
            </Chip>
            <span className="text-[13px] font-medium text-foreground">未能读取电量</span>
          </div>
          <p className="mt-1 text-xs leading-relaxed text-muted">
            {reading?.note ?? "该设备未提供协议，或处于休眠状态"}
          </p>
          {onOpenDebug && (
            <button
              type="button"
              onClick={onOpenDebug}
              className="mt-1.5 text-xs font-medium text-accent hover:underline"
            >
              打开调试台手动标定 →
            </button>
          )}
        </div>
      ) : (
        <div className="mt-2.5">
          <div className="flex items-baseline gap-1">
            <span className="text-[38px] font-semibold leading-none tabular-nums" style={{ color }}>
              {percent}
            </span>
            <span className="text-[15px]" style={{ color }}>
              %
            </span>
            <span className="ml-1.5 text-xs text-muted">{STATE_LABEL[state]}</span>
          </div>
          <ProgressBar
            aria-label="电量"
            value={percent}
            color={tone === "default" ? "default" : tone}
            size="sm"
            className="my-2"
          >
            <ProgressBar.Track>
              <ProgressBar.Fill style={{ background: color }} />
            </ProgressBar.Track>
          </ProgressBar>
          <div className="flex items-center justify-between gap-2">
            <span className="mono min-w-0 truncate text-[11px] text-muted" title={reading?.source}>
              数据来源：{reading?.source}
            </span>
            <span className="shrink-0 text-[11px] text-muted">
              {reading?.voltageMv ? `${(reading.voltageMv / 1000).toFixed(2)}V · ` : ""}
              {timeAgo(reading?.updatedAt ?? 0)}
            </span>
          </div>
        </div>
      )}
    </Card>
  );
}
