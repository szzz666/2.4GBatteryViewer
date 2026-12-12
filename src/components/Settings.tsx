import { useEffect, useState } from "react";
import { Button, Card, NumberField, Separator, Slider, Spinner, Switch } from "@heroui/react";
import { CheckCircleIcon } from "@heroicons/react/24/outline";
import type { AppSettings, DeviceSnapshot } from "../types";
import { STYLE_OPTIONS } from "../views/displayStyle";
import { DevicePicker } from "./DevicePicker";
import type { SaveState } from "../App";

const PRESETS = [5, 10, 30, 60, 300];

interface Props {
  settings: AppSettings;
  devices: DeviceSnapshot[];
  saveState?: SaveState;
  onChange: (patch: Partial<AppSettings>) => void;
  onClose: () => void;
}

/** 一组互斥按钮（替代 antd 的 Segmented） */
function Segmented<T extends string | number>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: { label: string; value: T }[];
  onChange: (v: T) => void;
}) {
  return (
    <div className="flex w-full gap-1">
      {options.map((o) => (
        <Button
          key={String(o.value)}
          size="sm"
          fullWidth
          variant={o.value === value ? "primary" : "outline"}
          onPress={() => onChange(o.value)}
          className="min-w-0 flex-1 px-1 text-[11px]"
        >
          {o.label}
        </Button>
      ))}
    </div>
  );
}

function Section({
  title,
  extra,
  children,
}: {
  title: string;
  extra?: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <Card className="mb-3 gap-0 border border-border/60 bg-surface px-3 py-2.5 shadow-none">
      <div className="mb-2 flex items-center justify-between gap-2">
        <span className="text-[13px] font-semibold text-foreground">{title}</span>
        {extra}
      </div>
      {children}
    </Card>
  );
}

function Toggle({
  checked,
  onChange,
  label,
 }: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
}) {
  return (
    // Switch.Content 是 RAC 的 SwitchButton（真正可点击的 label）；少了它，
    // 点是能看见但点不动的，所有开关都会"点击无反应"。
    <Switch isSelected={checked} onChange={onChange} aria-label={label} size="sm">
      <Switch.Content>
        <Switch.Control>
          <Switch.Thumb />
        </Switch.Control>
      </Switch.Content>
    </Switch>
  );
}

export function SettingsPanel({ settings, devices, saveState, onChange }: Props) {
  const [custom, setCustom] = useState(Math.round(settings.refreshMs / 1000));
  useEffect(() => {
    setCustom(Math.round(settings.refreshMs / 1000));
  }, [settings.refreshMs]);

  const seconds = Math.round(settings.refreshMs / 1000);

  return (
    <div>
      <div className="mb-2.5 flex items-center gap-1.5">
        <span className="text-[11px] text-muted">改动立即生效并自动保存</span>
        {saveState === "saved" && (
          <span className="flex items-center gap-1 text-[11px] text-success">
            <CheckCircleIcon className="size-3.5" /> 已保存
          </span>
        )}
        {saveState === "saving" && (
          <span className="flex items-center gap-1 text-[11px] text-muted">
            <Spinner size="sm" /> 保存中
          </span>
        )}
      </div>

      <Section title="自动刷新频率">
        <Segmented
          value={PRESETS.includes(seconds) ? seconds : -1}
          options={PRESETS.map((s) => ({ label: s < 60 ? s + " 秒" : s / 60 + " 分钟", value: s }))}
          onChange={(v) => {
            if (v > 0) onChange({ refreshMs: v * 1000 });
          }}
        />
        <div className="mt-2.5 flex flex-wrap items-center gap-2">
          <NumberField
            value={custom}
            minValue={2}
            maxValue={3600}
            onChange={(v) => setCustom(Number.isFinite(v) ? v : 30)}
            aria-label="自定义刷新秒数"
            className="w-[124px] shrink-0"
          >
            <NumberField.Group>
              <NumberField.DecrementButton aria-label="减少">−</NumberField.DecrementButton>
              <NumberField.Input className="min-w-0 flex-1 text-center text-xs" />
              <NumberField.IncrementButton aria-label="增加">+</NumberField.IncrementButton>
            </NumberField.Group>
          </NumberField>
          <span className="text-[11px] text-muted">秒</span>
          <Button
            size="sm"
            variant="outline"
            className="shrink-0"
            onPress={() => {
              if (Number.isFinite(custom) && custom >= 2) onChange({ refreshMs: custom * 1000 });
            }}
          >
            应用
          </Button>
        </div>
        <p className="mt-1.5 text-[11px] text-muted">可填 2 ~ 3600 秒；点上面的预设可一键切换</p>
      </Section>

      <Section
        title="任务栏显示"
        extra={
          <Toggle
            label="任务栏显示"
            checked={settings.taskbarEnabled}
            onChange={(v) => onChange({ taskbarEnabled: v })}
          />
        }
      >
        <span className="text-[11px] leading-relaxed text-muted">
          在任务栏右侧常驻一条电量小条，Explorer 重启后自动贴回原位。
        </span>
        {settings.taskbarEnabled && (
          <>
            <Separator className="my-2.5" />
            <span className="text-xs text-foreground">字号</span>
            <div className="mt-1.5">
              <Segmented
                value={settings.taskbarSize}
                options={[
                  { label: "小", value: "small" },
                  { label: "标准", value: "normal" },
                  { label: "大", value: "large" },
                ]}
                onChange={(v) => onChange({ taskbarSize: String(v) })}
              />
            </div>
            <Separator className="my-2.5" />
            <span className="text-xs text-foreground">样式</span>
            <div className="mt-1.5">
              <Segmented
                value={settings.taskbarStyle ?? 1}
                options={STYLE_OPTIONS.map((o) => ({ label: o.label, value: o.value }))}
                onChange={(v) => onChange({ taskbarStyle: Number(v) })}
              />
            </div>
            <Separator className="my-2.5" />
            <span className="text-xs text-foreground">显示的设备</span>
            <DevicePicker
              devices={devices}
              selected={settings.taskbarDevices}
              onChange={(keys) => onChange({ taskbarDevices: keys })}
            />
          </>
        )}
      </Section>

      <Section
        title="悬浮框"
        extra={
          <Toggle
            label="悬浮框"
            checked={settings.floatVisible}
            onChange={(v) => onChange({ floatVisible: v })}
          />
        }
      >
        <span className="text-[11px] leading-relaxed text-muted">
          半透明单行小窗，可拖动；锁定后位置固定。面板顶栏可以随时开关。
        </span>
        {settings.floatVisible && (
          <>
            <Separator className="my-2.5" />
            <SliderRow
              label="大小"
              min={80}
              max={180}
              step={5}
              value={Math.round((settings.floatZoom ?? 1) * 100)}
              onChange={(v) => onChange({ floatZoom: v / 100 })}
            />
            <SliderRow
              label="不透明度"
              min={15}
              max={100}
              value={Math.round((settings.floatOpacity ?? 0.72) * 100)}
              onChange={(v) => onChange({ floatOpacity: v / 100 })}
            />
            <Separator className="my-2.5" />
            <span className="text-xs text-foreground">样式</span>
            <div className="mt-1.5">
              <Segmented
                value={settings.floatStyle ?? 1}
                options={STYLE_OPTIONS.map((o) => ({ label: o.label, value: o.value }))}
                onChange={(v) => onChange({ floatStyle: Number(v) })}
              />
            </div>
            <Separator className="my-2.5" />
            <span className="text-xs text-foreground">显示的设备</span>
            <DevicePicker
              devices={devices}
              selected={settings.floatDevices}
              onChange={(keys) => onChange({ floatDevices: keys })}
            />
          </>
        )}
      </Section>

      <Section
        title="开机自启"
        extra={
          <Toggle
            label="开机自启"
            checked={settings.autostart}
            onChange={(v) => onChange({ autostart: v })}
          />
        }
      >
        <span className="text-[11px] leading-relaxed text-muted">
          写入当前用户注册表 Run 项，无需管理员权限；启动后静默到托盘。
        </span>
      </Section>

      <Section title={"低电量提醒 · " + settings.warnPercent + "%"}>
        <SliderRow
          label="阈值"
          min={5}
          max={50}
          value={settings.warnPercent}
          onChange={(v) => onChange({ warnPercent: v })}
        />
      </Section>

      <Section title="不显示的设备">
        <span className="text-[11px] leading-relaxed text-muted">
          勾选后该设备在面板、任务栏、悬浮框里都不再出现；随时取消勾选即可恢复。
        </span>
        <DevicePicker
          devices={devices}
          selected={settings.hidden}
          onChange={(keys) => onChange({ hidden: keys })}
          invert
        />
      </Section>

      <Section title="主题">
        <Segmented
          value={settings.theme}
          options={[
            { label: "跟随系统", value: "auto" },
            { label: "深色", value: "dark" },
            { label: "浅色", value: "light" },
          ]}
          onChange={(v) => onChange({ theme: String(v) })}
        />
      </Section>
    </div>
  );
}

/** 带右侧百分比读数的滑块 */
function SliderRow({
  label,
  min,
  max,
  step = 1,
  value,
  onChange,
}: {
  label: string;
  min: number;
  max: number;
  step?: number;
  value: number;
  onChange: (v: number) => void;
}) {
  return (
    <div className="flex items-center gap-2 py-1">
      <span className="w-14 shrink-0 text-xs text-muted">{label}</span>
      <Slider
        aria-label={label}
        minValue={min}
        maxValue={max}
        step={step}
        value={value}
        onChange={(v) => onChange(Number(Array.isArray(v) ? v[0] : v))}
        className="flex-1"
      >
        <Slider.Track
          className="cursor-pointer"
          onClick={(e) => {
            // RAC 的滑块只有拖 thumb 才改变值，点轨道没反应；
            // 这里补一个点轨道直接定位的行为（拖 thumb 的点击会被下面的判断放行）
            const target = e.target as HTMLElement;
            if (target.closest("input") || target.closest('[role="slider"]') || target.closest(".slider__thumb")) {
              return;
            }
            const rect = e.currentTarget.getBoundingClientRect();
            if (rect.width <= 0) return;
            const ratio = Math.max(0, Math.min(1, (e.clientX - rect.left) / rect.width));
            const raw = min + ratio * (max - min);
            const snapped = Math.round(raw / step) * step;
            onChange(Math.min(max, Math.max(min, snapped)));
          }}
        >
          <Slider.Fill />
          <Slider.Thumb />
        </Slider.Track>
      </Slider>
      <span className="mono w-10 shrink-0 text-right text-[11px] text-muted">{value}{label === "阈值" ? "%" : "%"}</span>
    </div>
  );
}
