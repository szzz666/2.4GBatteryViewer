import { useEffect, useLayoutEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ArrowsPointingOutIcon,
  LockClosedIcon,
  LockOpenIcon,
  XMarkIcon,
} from "@heroicons/react/24/outline";
import { api } from "../api";
import type { AppSettings, SnapshotEvent } from "../types";
import { levelColorFor, resolveDark } from "../theme";
import { DeviceChip } from "../components/DeviceChip";
import { chipTokens, floatContainer, normalizeStyle } from "./displayStyle";
import { pickDevices, shortName } from "./Taskbar";

interface Props {
  snapshot: SnapshotEvent | null;
  settings: AppSettings;
  onPatch: (patch: Partial<AppSettings>) => void;
  onOpenPanel: () => void;
}

export function Float({ snapshot, settings, onPatch, onOpenPanel }: Props) {
  const locked = settings.floatLocked;
  const dragging = useRef(false);
  const moveTimer = useRef<number | undefined>(undefined);
  const rootRef = useRef<HTMLDivElement>(null);

  const zoom = Math.min(1.8, Math.max(0.8, settings.floatZoom ?? 1));
  const opacity = Math.min(1, Math.max(0.15, settings.floatOpacity ?? 0.72));
  // 悬浮框是独立窗口：跟随应用主题（auto = 跟随系统），深浅两套配色分开调
  const dark = resolveDark(settings.theme);
  const style = normalizeStyle(settings.floatStyle);
  const tokens = chipTokens(style, !dark);
  const container = floatContainer(style, !dark, opacity);
  const devices = pickDevices(snapshot?.devices ?? [], settings.floatDevices ?? []);
  const allHidden =
    (snapshot?.devices ?? []).length > 0 && (snapshot?.devices ?? []).every((d) => d.hidden);

  // 单行显示，窗口尺寸跟着内容走
  useLayoutEffect(() => {
    const el = rootRef.current;
    if (!el) return;
    const id = window.setTimeout(() => {
      const style = window.getComputedStyle(el);
      const padL = parseFloat(style.paddingLeft) || 0;
      const padR = parseFloat(style.paddingRight) || 0;
      let content = 0;
      el.querySelectorAll<HTMLElement>(":scope > span, :scope > div").forEach((n) => {
        const r = n.getBoundingClientRect();
        if (r.width > 0) content += r.width + (parseFloat(style.gap) || 0);
      });
      const w = Math.ceil(content + padL + padR);
      const h = Math.ceil(el.getBoundingClientRect().height);
      // 尺寸没变就不要调用，避免 set_size 触发 onMoved 把位置写乱
      const curW = Math.round(el.getBoundingClientRect().width);
      if (w > 80 && h > 20 && Math.abs(w - curW) > 2) {
        void api.resizeFloat(w, h).catch(() => undefined);
      }
    }, 160);
    return () => window.clearTimeout(id);
  }, [devices.map((d) => d.device.key + ":" + (d.reading?.percent ?? "-")).join(","), zoom, locked, dark, style]);

  useEffect(() => {
    let un: (() => void) | undefined;
    (async () => {
      try {
        const win = getCurrentWindow();
        un = await win.onMoved(({ payload }) => {
          if (locked || dragging.current) return;
          // 拖动时每秒几十次回调，节流后再落盘
          if (moveTimer.current) window.clearTimeout(moveTimer.current);
          moveTimer.current = window.setTimeout(() => {
            void api.saveFloatPosition(payload.x, payload.y).catch(() => undefined);
          }, 400);
        });
      } catch {
        /* ignore */
      }
    })();
    return () => {
      if (moveTimer.current) window.clearTimeout(moveTimer.current);
      un?.();
    };
  }, [locked]);

  const startDrag = async (e: React.MouseEvent) => {
    if (locked) return;
    if ((e.target as HTMLElement).closest("button")) return;
    dragging.current = true;
    try {
      await api.startDrag();
    } catch {
      /* ignore */
    } finally {
      setTimeout(() => {
        dragging.current = false;
      }, 400);
    }
  };

  const toggleLock = async () => {
    const next = !locked;
    onPatch({ floatLocked: next });
    try {
      await api.setFloatLocked(next);
    } catch {
      /* ignore */
    }
  };

  const close = async () => {
    try {
      await api.closeFloat();
    } catch {
      /* ignore */
    }
    onPatch({ floatVisible: false });
  };

  // ---- 深 / 浅两套配色（容器 + 胶囊分别取） ----
  const fg = tokens.fg;
  const muted = tokens.muted;
  const chipBg = tokens.chipBg;
  const chipBorder = tokens.chipBorder;
  const boltColor = dark ? "#fbbf24" : "#d97706";
  const gripColor = dark ? "rgba(255,255,255,0.22)" : "rgba(15,23,42,0.2)";

  const btn = Math.round(22 * zoom);

  const iconButton = (
    label: string,
    onClick: () => void,
    icon: React.ReactNode,
    color = fg,
  ) => (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      style={{ width: btn, height: btn, color }}
      className="grid shrink-0 place-items-center rounded-lg transition-colors hover:bg-black/10 dark:hover:bg-white/10"
    >
      {icon}
    </button>
  );

  return (
    <div
      ref={rootRef}
      onMouseDown={startDrag}
      style={{
        height: "100%",
        display: "inline-flex",
        alignItems: "center",
        gap: 6 * zoom,
        padding: `${5 * zoom}px ${7 * zoom}px`,
        borderRadius: 14,
        background: container.bg,
        border: `1px solid ${container.border}`,
        boxShadow: container.shadow,
        backdropFilter: container.blur,
        color: fg,
        fontSize: 12 * zoom,
        whiteSpace: "nowrap",
        overflow: "hidden",
        cursor: locked ? "default" : "grab",
        userSelect: "none",
        fontVariantNumeric: "tabular-nums",
        fontFamily: '"Segoe UI Variable Text","Segoe UI","Microsoft YaHei UI",system-ui,sans-serif',
      }}
    >
      {/* 拖动把手 */}
      <span
        style={{
          width: 3 * zoom,
          height: "42%",
          borderRadius: 2,
          flex: "none",
          background: gripColor,
        }}
      />

      {devices.length === 0 && (
        <span
          style={{
            height: 22 * zoom,
            display: "inline-flex",
            alignItems: "center",
            padding: `0 ${tokens.chipPadR * zoom}px 0 ${tokens.chipPadL * zoom}px`,
            borderRadius: tokens.chipRadius,
            background: chipBg,
            border: `1px solid ${chipBorder}`,
            color: muted,
            textShadow: tokens.textShadow,
            fontSize: 11.5 * zoom,
            flex: "none",
          }}
        >
          {allHidden ? "设备已隐藏" : "等待电量…"}
        </span>
      )}

      {devices.map((snap) => (
        <DeviceChip
          key={snap.device.key}
          tokens={tokens}
          kind={snap.device.kind}
          name={shortName(snap.device.name)}
          percent={snap.reading?.percent ?? null}
          color={levelColorFor(snap.reading?.percent ?? null, !dark)}
          scale={zoom}
          boltColor={boltColor}
          charging={snap.reading?.state === "charging"}
        />
      ))}

      {/* 刻意不用 Tooltip：气泡会盖住按钮、吞掉点击 */}
      <div style={{ display: "inline-flex", alignItems: "center", gap: 1, marginLeft: 2 * zoom, flex: "none" }}>
        {iconButton(
          locked ? "解锁" : "锁定位置",
          () => void toggleLock(),
          locked ? (
            <LockClosedIcon style={{ width: 14 * zoom }} />
          ) : (
            <LockOpenIcon style={{ width: 14 * zoom }} />
          ),
          locked ? boltColor : fg,
        )}
        {iconButton(
          "打开面板",
          onOpenPanel,
          <ArrowsPointingOutIcon style={{ width: 14 * zoom }} />,
        )}
        {iconButton("关闭悬浮框", () => void close(), <XMarkIcon style={{ width: 14 * zoom }} />)}
      </div>
    </div>
  );
}
