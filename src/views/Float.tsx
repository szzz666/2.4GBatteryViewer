import { useEffect, useLayoutEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  ArrowsPointingOutIcon,
  BoltIcon,
  LockClosedIcon,
  LockOpenIcon,
  XMarkIcon,
} from "@heroicons/react/24/outline";
import { deviceIcon } from "../icons";
import { api } from "../api";
import type { AppSettings, SnapshotEvent } from "../types";
import { levelColorFor, resolveDark } from "../theme";
import { BatteryGlyph } from "../components/BatteryGlyph";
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
  }, [devices.map((d) => d.device.key + ":" + (d.reading?.percent ?? "-")).join(","), zoom, locked, dark]);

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

  // ---- 深 / 浅两套配色 ----
  const fg = dark ? "#eef2f8" : "#131722";
  const muted = dark ? "rgba(238,242,248,0.62)" : "rgba(19,23,34,0.6)";
  const chipBg = dark ? "rgba(255,255,255,0.07)" : "rgba(15,23,42,0.05)";
  const chipBorder = dark ? "rgba(255,255,255,0.09)" : "rgba(15,23,42,0.08)";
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
        background: dark
          ? `rgba(22, 25, 32, ${opacity})`
          : `rgba(255, 255, 255, ${opacity})`,
        border: `1px solid ${dark ? "rgba(255,255,255,0.10)" : "rgba(15,23,42,0.10)"}`,
        boxShadow: dark
          ? "0 8px 24px rgba(0,0,0,0.35)"
          : "0 8px 24px rgba(15,23,42,0.14)",
        backdropFilter: "blur(16px) saturate(1.3)",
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
            padding: `0 ${9 * zoom}px`,
            borderRadius: 999,
            background: chipBg,
            border: `1px solid ${chipBorder}`,
            color: muted,
            fontSize: 11.5 * zoom,
            flex: "none",
          }}
        >
          {allHidden ? "设备已隐藏" : "等待电量…"}
        </span>
      )}

      {devices.map((snap) => {
        const p = snap.reading?.percent ?? null;
        const color = levelColorFor(p, !dark);
        return (
          <span
            key={snap.device.key}
            style={{
              height: 22 * zoom,
              display: "inline-flex",
              alignItems: "center",
              gap: 4 * zoom,
              padding: `0 ${9 * zoom}px 0 ${7 * zoom}px`,
              borderRadius: 999,
              background: chipBg,
              border: `1px solid ${chipBorder}`,
              flex: "none",
            }}
          >
            <span
              style={{
                width: 14 * zoom,
                height: 14 * zoom,
                display: "grid",
                placeItems: "center",
                color: muted,
                flex: "none",
              }}
            >
              {deviceIcon(snap.device.kind, "size-full")}
            </span>
            <span
              style={{
                maxWidth: 150 * zoom,
                overflow: "hidden",
                textOverflow: "ellipsis",
                fontSize: 12 * zoom,
                color: muted,
              }}
            >
              {shortName(snap.device.name)}
            </span>
            <BatteryGlyph percent={p} color={color} scale={zoom} />
            <span style={{ fontWeight: 700, color, fontSize: 13 * zoom, lineHeight: 1 }}>
              {p == null ? "—" : p}
              {p == null ? "" : (
                <small style={{ fontSize: 9 * zoom, fontWeight: 600, opacity: 0.8, marginLeft: 0.5 }}>
                  %
                </small>
              )}
            </span>
            {snap.reading?.state === "charging" && (
              <BoltIcon style={{ width: 10 * zoom, color: boltColor, flex: "none" }} />
            )}
          </span>
        );
      })}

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
