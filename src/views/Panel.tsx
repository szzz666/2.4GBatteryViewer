import { useMemo } from "react";
import { Button, Drawer, EmptyState, Spinner, Tooltip, useOverlayState } from "@heroui/react";
import {
  ArrowPathIcon,
  ArrowPathRoundedSquareIcon,
  BugAntIcon,
  CheckCircleIcon,
  Cog6ToothIcon,
  ComputerDesktopIcon,
  EyeSlashIcon,
  SignalIcon,
  XMarkIcon,
} from "@heroicons/react/24/outline";
import type { AppSettings, SnapshotEvent } from "../types";
import { BatteryCard } from "../components/BatteryCard";
import { SettingsPanel } from "../components/Settings";
import appIcon from "../assets/app-icon.png";
import type { SaveState } from "../App";

interface Props {
  snapshot: SnapshotEvent | null;
  settings: AppSettings;
  saveState: SaveState;
  onPatch: (patch: Partial<AppSettings>) => void;
  onRefresh: () => void;
  onOpenDebug: () => void;
  onRescan: () => void;
  onFlushSave: () => void;
  onResetSettings: () => void;
}

const KIND_ORDER: Record<string, number> = {
  mouse: 0,
  keyboard: 1,
  combo: 2,
  headset: 3,
  receiver: 4,
  other: 5,
};

export function Panel({
  snapshot,
  settings,
  saveState,
  onPatch,
  onRefresh,
  onOpenDebug,
  onRescan,
  onFlushSave,
  onResetSettings,
}: Props) {
  const drawer = useOverlayState({
    onOpenChange: (open) => {
      if (!open) onFlushSave();
    },
  });

  const all = snapshot?.devices ?? [];
  // 主页只展示真正读到电量的设备；识别到但读不出电量的（耳机固件不上报、休眠中的键鼠等）
  // 只在调试台里出现，免得主面板被一堆“未读取”占满。
  const devices = all.filter((d) => !d.hidden && d.reading?.percent != null);
  const hiddenDevices = all.filter((d) => d.hidden);
  const unreadable = all.filter((d) => !d.hidden && d.reading?.percent == null).length;

  const sorted = useMemo(
    () =>
      [...devices].sort(
        (a, b) => (KIND_ORDER[a.device.kind] ?? 9) - (KIND_ORDER[b.device.kind] ?? 9),
      ),
    [devices],
  );

  const avg = useMemo(() => {
    const vals = sorted.map((d) => d.reading?.percent).filter((v): v is number => v != null);
    if (!vals.length) return null;
    return Math.round(vals.reduce((a, b) => a + b, 0) / vals.length);
  }, [sorted]);

  const restore = (key: string) => onPatch({ hidden: settings.hidden.filter((k) => k !== key) });

  /** 主页卡片改名：空字符串 = 删掉别名，恢复系统识别到的原名 */
  const rename = (key: string, name: string) => {
    const next = { ...settings.aliases };
    if (name) next[key] = name;
    else delete next[key];
    onPatch({ aliases: next });
  };

  return (
    <div className="flex h-full min-h-0 flex-col overflow-hidden">
      {/* 顶栏 */}
      <div className="flex flex-none items-center justify-between gap-3 border-b border-border/60 px-4 pb-3 pt-3.5">
        <div className="flex flex-none items-center gap-2.5">
          {/* 顶栏 logo 直接用程序图标，和窗口/托盘图标保持一致 */}
          <img
            src={appIcon}
            alt=""
            aria-hidden="true"
            className="size-9 flex-none rounded-[10px] shadow-sm"
          />
          <div>
            <div className="whitespace-nowrap text-[15px] font-semibold leading-tight text-foreground">
              2.4G 外设电量
            </div>
            <div className="whitespace-nowrap text-[11px] leading-tight text-muted">
              {sorted.length} 台设备
              {avg !== null ? ` · 平均 ${avg}%` : ""}
              {snapshot?.scanning ? " · 扫描中…" : ""}
            </div>
          </div>
        </div>

        <div className="flex flex-none items-center gap-1.5">
          <Tooltip.Root>
            <Tooltip.Trigger>
              <Button isIconOnly size="sm" variant="outline" aria-label="刷新" onPress={onRefresh}>
                <ArrowPathIcon className="size-4" />
              </Button>
            </Tooltip.Trigger>
            <Tooltip.Content>立即刷新（会重新探测所有协议）</Tooltip.Content>
          </Tooltip.Root>

          <Tooltip.Root>
            <Tooltip.Trigger>
              <Button
                isIconOnly
                size="sm"
                variant={settings.taskbarEnabled ? "primary" : "outline"}
                aria-label="任务栏显示"
                onPress={() => onPatch({ taskbarEnabled: !settings.taskbarEnabled })}
              >
                <SignalIcon className="size-4" />
              </Button>
            </Tooltip.Trigger>
            <Tooltip.Content>{settings.taskbarEnabled ? "关闭任务栏显示" : "显示到任务栏"}</Tooltip.Content>
          </Tooltip.Root>

          <Tooltip.Root>
            <Tooltip.Trigger>
              <Button
                isIconOnly
                size="sm"
                variant={settings.floatVisible ? "primary" : "outline"}
                aria-label="悬浮框"
                onPress={() => onPatch({ floatVisible: !settings.floatVisible })}
              >
                <ComputerDesktopIcon className="size-4" />
              </Button>
            </Tooltip.Trigger>
            <Tooltip.Content>{settings.floatVisible ? "关闭悬浮框" : "显示悬浮框"}</Tooltip.Content>
          </Tooltip.Root>

          <Tooltip.Root>
            <Tooltip.Trigger>
              <Button isIconOnly size="sm" variant="outline" aria-label="调试台" onPress={onOpenDebug}>
                <BugAntIcon className="size-4" />
              </Button>
            </Tooltip.Trigger>
            <Tooltip.Content>完整调试台</Tooltip.Content>
          </Tooltip.Root>
        </div>
      </div>

      {/* 设备列表 */}
      <div className="min-h-0 flex-1 overflow-y-auto overflow-x-hidden px-4 pb-4 pt-3">
        {sorted.length === 0 ? (
          <EmptyState className="mt-12 flex flex-col items-center gap-3 px-4 text-center">
            <p className="text-sm text-muted">
              {hiddenDevices.length > 0 && unreadable === 0
                ? `所有设备都被隐藏了（${hiddenDevices.length} 台）`
                : unreadable > 0
                  ? `${unreadable} 台设备暂时读不到电量，已隐藏；可在调试台里查看`
                  : "没有检测到支持的外设"}
            </p>
            {hiddenDevices.length > 0 ? (
              <Button variant="primary" onPress={() => onPatch({ hidden: [] })}>
                全部恢复显示
              </Button>
            ) : (
              <Button variant="primary" onPress={onRescan}>
                <ArrowPathRoundedSquareIcon className="size-4" /> 重新扫描
              </Button>
            )}
          </EmptyState>
        ) : (
          sorted.map((snap) => (
            <BatteryCard
              key={snap.device.key}
              snap={snap}
              onOpenDebug={onOpenDebug}
              onRename={rename}
            />
          ))
        )}

        {hiddenDevices.length > 0 && (
          <div className="mt-2 rounded-[10px] border border-dashed border-border px-3 py-2.5">
            <div className="mb-2 flex items-center gap-1.5">
              <EyeSlashIcon className="size-4 text-muted" />
              <span className="text-xs text-muted">已隐藏 {hiddenDevices.length} 台设备</span>
              <button
                type="button"
                className="text-xs font-medium text-accent hover:underline"
                onClick={() => onPatch({ hidden: [] })}
              >
                全部恢复
              </button>
            </div>
            <div className="flex flex-col gap-1">
              {hiddenDevices.map((d) => (
                <div key={d.device.key} className="flex items-center justify-between gap-2">
                  <span className="truncate text-xs text-muted">{d.device.name}</span>
                  <button
                    type="button"
                    className="shrink-0 text-xs font-medium text-accent hover:underline"
                    onClick={() => restore(d.device.key)}
                  >
                    恢复显示
                  </button>
                </div>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* 底栏 */}
      <div className="flex flex-none items-center justify-between border-t border-border/60 px-4 py-2">
        <div className="flex items-center gap-1.5">
          <span className="size-2 rounded-full bg-accent" />
          <span className="text-[11px] text-muted">
            每 {Math.round(settings.refreshMs / 1000)} 秒刷新
          </span>
          {saveState === "saved" && (
            <span className="flex items-center gap-1 text-[11px] text-success">
              <CheckCircleIcon className="size-3.5" /> 设置已保存
            </span>
          )}
          {saveState === "saving" && (
            <span className="flex items-center gap-1 text-[11px] text-muted">
              <Spinner size="sm" /> 保存中
            </span>
          )}
        </div>
        <Button size="sm" variant="ghost" onPress={drawer.open}>
          <Cog6ToothIcon className="size-4" /> 设置
        </Button>
      </div>

      <Drawer.Root state={drawer}>
        <Drawer.Backdrop variant="opaque" isDismissable>
          <Drawer.Content placement="right">
            <Drawer.Dialog className="w-[372px] max-w-[92vw]">
              <Drawer.Header>
                <Drawer.Heading>设置</Drawer.Heading>
                <Drawer.CloseTrigger aria-label="关闭">
                  <XMarkIcon className="size-4" />
                </Drawer.CloseTrigger>
              </Drawer.Header>
              <Drawer.Body>
                <SettingsPanel
                  settings={settings}
                  devices={all}
                  saveState={saveState}
                  onChange={onPatch}
                  onClose={() => {
                    onFlushSave();
                    drawer.close();
                  }}
                />
              </Drawer.Body>
              <Drawer.Footer>
                <div className="flex w-full items-center justify-between">
                  <Button variant="danger-soft" size="sm" onPress={onResetSettings}>
                    恢复默认
                  </Button>
                  <Button
                    variant="primary"
                    onPress={() => {
                      onFlushSave();
                      drawer.close();
                    }}
                  >
                    完成
                  </Button>
                </div>
              </Drawer.Footer>
            </Drawer.Dialog>
          </Drawer.Content>
        </Drawer.Backdrop>
      </Drawer.Root>
    </div>
  );
}
