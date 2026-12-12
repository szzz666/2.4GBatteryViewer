import { useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { BoltIcon } from "@heroicons/react/24/outline";
import { api, onSnapshot } from "../api";
import { deviceIcon } from "../icons";
import type { AppSettings, DeviceSnapshot, SnapshotEvent } from "../types";
import { levelColor, resolveDark } from "../theme";

interface Props {
  snapshot: SnapshotEvent | null;
  settings: AppSettings;
}

/**
 * 按配置挑选要显示的设备。
 * - 配了设备清单：只显示清单里、且没被隐藏的设备
 * - 清单里的设备一台都拿不到（被隐藏/拔掉）：退回显示所有读到电量的设备
 * - 全都读不到电量：至少把前几台设备名显示出来，不要一直"等待电量…"
 */
export function pickDevices(
  devices: DeviceSnapshot[],
  wanted: string[],
): DeviceSnapshot[] {
  const visible = devices.filter((d) => !d.hidden);
  const withReading = visible.filter((d) => d.reading?.percent != null);
  let list = wanted.length
    ? visible.filter((d) => wanted.includes(d.device.key))
    : withReading;
  if (list.length === 0) list = withReading;
  if (list.length === 0) list = visible.slice(0, 3);
  const order: Record<string, number> = { mouse: 0, keyboard: 1, combo: 2, headset: 3 };
  return [...list].sort(
    (a, b) => (order[a.device.kind] ?? 9) - (order[b.device.kind] ?? 9),
  );
}

export function shortName(name: string) {
  return (
    name
      .replace(/\s*(receiver|无线接收器|接收器)\s*/i, "")
      .replace(/\s*\(.*?\)\s*/g, "")
      .trim() || name
  );
}

/** 迷你电池图标：外框跟随文字颜色，内部按电量填充语义色 */
function BatteryGlyph({
  percent,
  color,
  scale,
}: {
  percent: number | null;
  color: string;
  scale: number;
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

export function Taskbar({ snapshot: outer, settings }: Props) {
  const rootRef = useRef<HTMLDivElement>(null);

  // 心跳：透明窗口一旦 WebView2 停止绘制，整条药丸就等于"消失"，
  // 后端 20 秒收不到心跳会重载页面，把药丸救回来。
  useEffect(() => {
    const ping = () => {
      void api.taskbarPing().catch(() => undefined);
    };
    ping();
    const t = window.setInterval(ping, 4000);
    return () => window.clearInterval(t);
  }, []);

  // 任务栏窗口是自己创建出来的，可能错过挂载前的事件广播，因此这里自持一份快照
  const [own, setOwn] = useState<SnapshotEvent | null>(null);

  // 任务栏跟随"系统主题"，和应用里的深浅色设置无关；
  // 读不到时退回应用自己的深浅色设置。
  const [sysLight, setSysLight] = useState<boolean | null>(null);
  useEffect(() => {
    let alive = true;
    const read = () => {
      void api
        .systemLightTheme()
        .then((v) => {
          if (alive) setSysLight(v ?? null);
        })
        .catch(() => undefined);
    };
    read();
    const t = window.setInterval(read, 15000);
    const onVis = () => {
      if (document.visibilityState === "visible") read();
    };
    document.addEventListener("visibilitychange", onVis);
    return () => {
      alive = false;
      window.clearInterval(t);
      document.removeEventListener("visibilitychange", onVis);
    };
  }, []);

  useEffect(() => {
    let alive = true;
    // 窗口创建得比引擎首轮扫描早，快照可能还是空的 —— 轮询到真的读到电量为止
    (async () => {
      for (let i = 0; i < 40 && alive; i++) {
        try {
          const s = await api.snapshot();
          if (!alive) return;
          setOwn(s);
          if (s && s.devices && s.devices.some((d) => d.reading && d.reading.percent != null)) {
            return;
          }
        } catch {
          /* 引擎尚未就绪，继续等 */
        }
        await new Promise((r) => setTimeout(r, 500));
      }
    })();
    const un = onSnapshot((s) => setOwn(s));
    return () => {
      alive = false;
      un();
    };
  }, []);

  // 取"更新的一份"：自己轮询到的快照只用于窗口刚建好、还没收到广播时的占位；
  // 一旦主窗口把更新的快照推下来（outer），必须立刻改用 outer。
  const snapshot = useMemo(() => {
    if (!own) return outer;
    if (!outer) return own;
    const a = outer.refreshedAt ?? 0;
    const b = own.refreshedAt ?? 0;
    return a >= b ? outer : own;
  }, [own, outer]);
  const devices = pickDevices(snapshot?.devices ?? [], settings.taskbarDevices ?? []);
  const allHidden =
    (snapshot?.devices ?? []).length > 0 &&
    (snapshot?.devices ?? []).every((d) => d.hidden);

  const light = sysLight ?? !resolveDark(settings.theme);

  // 内容宽度变化后通知后端调整窗口宽度：多测几次，直到设备都渲染出来
  useLayoutEffect(() => {
    const el = rootRef.current;
    if (!el) return;
    let cancelled = false;
    let tries = 0;

    const measure = () => {
      if (cancelled) return false;
      const style = window.getComputedStyle(el);
      const padL = parseFloat(style.paddingLeft) || 0;
      const padR = parseFloat(style.paddingRight) || 0;
      const gap = parseFloat(style.gap) || 0;
      let content = 0;
      let count = 0;
      el.querySelectorAll<HTMLElement>(":scope > span").forEach((n) => {
        const r = n.getBoundingClientRect();
        if (r.width > 0) {
          content += r.width + gap;
          count++;
        }
      });
      if (count > 0 && content > 40) {
        const w = Math.ceil(content + padL + padR - gap);
        if (Math.abs(w - (settings.taskbarWidth ?? 0)) > 4) {
          void api.resizeTaskbar(w).catch(() => undefined);
        }
        return true;
      }
      return false;
    };

    const tick = () => {
      if (cancelled) return;
      const done = measure();
      tries++;
      if (!done && tries < 20) window.setTimeout(tick, 250);
    };
    tick();

    return () => {
      cancelled = true;
    };
  }, [
    devices.map((d) => d.device.key + ":" + (d.reading?.percent ?? "-")).join(","),
    settings.taskbarWidth,
    settings.taskbarSize,
    light,
  ]);

  const size = settings.taskbarSize ?? "normal";
  const scale = size === "small" ? 0.9 : size === "large" ? 1.14 : 1;

  // 配色跟着任务栏（系统主题）走，而不是应用自己的深浅色
  const fg = light ? "#1b2430" : "#eef2f8";
  const chipBg = light ? "rgba(0,0,0,0.055)" : "rgba(255,255,255,0.075)";
  const chipBorder = light ? "rgba(0,0,0,0.07)" : "rgba(255,255,255,0.085)";
  const muted = light ? "rgba(27,36,48,0.6)" : "rgba(238,242,248,0.62)";

  return (
    <div
      ref={rootRef}
      title={
        devices.length
          ? devices
              .map((d) => shortName(d.device.name) + " " + (d.reading?.percent ?? "—") + "%")
              .join("  ·  ")
          : allHidden
            ? "设备已在设置里隐藏"
            : "未检测到设备"
      }
      style={{
        height: "100%",
        display: "inline-flex",
        alignItems: "center",
        // 只显示内容：无底、无边框，内容右对齐贴住托盘一侧
        justifyContent: "flex-end",
        gap: 5 * scale,
        padding: "0 3px",
        background: "transparent",
        color: fg,
        fontSize: 12 * scale,
        whiteSpace: "nowrap",
        overflow: "hidden",
        userSelect: "none",
        fontVariantNumeric: "tabular-nums",
        fontFamily: '"Segoe UI Variable Text","Segoe UI","Microsoft YaHei UI",system-ui,sans-serif',
      }}
    >
      {devices.length === 0 && (
        <span
          style={{
            height: 20 * scale,
            display: "inline-flex",
            alignItems: "center",
            padding: `0 ${8 * scale}px`,
            borderRadius: 999,
            background: chipBg,
            border: `1px solid ${chipBorder}`,
            color: muted,
            fontSize: 11.5 * scale,
            flex: "none",
          }}
        >
          {allHidden ? "设备已隐藏" : "等待电量…"}
        </span>
      )}
      {devices.map((snap) => {
        const p = snap.reading?.percent ?? null;
        const color = levelColor(p);
        return (
          <span
            key={snap.device.key}
            style={{
              height: 20 * scale,
              display: "inline-flex",
              alignItems: "center",
              gap: 4 * scale,
              padding: `0 ${8 * scale}px 0 ${6 * scale}px`,
              borderRadius: 999,
              background: chipBg,
              border: `1px solid ${chipBorder}`,
              flex: "none",
            }}
          >
            <span
              style={{
                width: 14 * scale,
                height: 14 * scale,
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
                maxWidth: 84 * scale,
                overflow: "hidden",
                textOverflow: "ellipsis",
                fontSize: 11.5 * scale,
                color: muted,
              }}
            >
              {shortName(snap.device.name)}
            </span>
            <BatteryGlyph percent={p} color={color} scale={scale} />
            <span style={{ fontWeight: 700, color, fontSize: 12 * scale, lineHeight: 1 }}>
              {p == null ? "—" : p}
              {p == null ? "" : (
                <small style={{ fontSize: 9 * scale, fontWeight: 600, opacity: 0.8, marginLeft: 0.5 }}>
                  %
                </small>
              )}
            </span>
            {snap.reading?.state === "charging" && (
              <BoltIcon style={{ width: 10 * scale, color: "#fbbf24", flex: "none" }} />
            )}
          </span>
        );
      })}
    </div>
  );
}
