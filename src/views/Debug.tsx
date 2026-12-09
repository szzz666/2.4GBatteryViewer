import { useEffect, useMemo, useState } from "react";
import { Button, Card, Chip, EmptyState, Spinner } from "@heroui/react";
import { ArrowPathIcon } from "@heroicons/react/24/outline";
import { api, hex, parseHexInput } from "../api";
import type {
  DeviceInfo,
  HidInterface,
  ProbeResult,
  ProtocolMeta,
  ProtocolTry,
  ReportIdProbe,
} from "../types";
import "./Debug.css";

function u16(v: number) {
  return "0x" + v.toString(16).toUpperCase().padStart(4, "0");
}

const QUICK: Array<[string, number[]]> = [
  ["HID++ ping", [0x10, 0xff, 0x10, 0x0f, 0x00, 0x00, 0x05]],
  ["HID++ 1004", [0x11, 0xff, 0x00, 0x0f, 0x10, 0x04, 0x00]],
  ["Nordic 电池", [0x08, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x49]],
  ["CM 查询", [0x55, 0x65, 0x01]],
  ["CM 初始化", [0x55, 0x65, 0x00]],
  ["CM 0xFD 查询", [0xfd, 0x55, 0x65, 0x01]],
  ["CM 0xBC 查询", [0xbc, 0x55, 0x65, 0x01]],
  ["MCHOSE 0x55", [0x00, 0x55, 0x65, 0x01]],
  ["Razer 电量", [0x00, 0x1f, 0x00, 0x00, 0x00, 0x02, 0x07, 0x80]],
  ["AULA AA 10", [0x00, 0xaa, 0x10, 0x00]],
  ["AULA AA A0", [0x00, 0xaa, 0xa0, 0x00]],
  ["AULA 13 05", [0x13, 0x05, 0x01, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x19]],
  ["AULA R55 电量", [0x55, 0x65, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["AULA R55 EQ", [0x55, 0x73, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["AULA 鼠标 0x30", [0x0b, 0x55, 0x30, 0x01, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["AULA 鼠标在线 0xED", [0x0b, 0x55, 0xed, 0x01, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
  ["AULA 鼠标信息 0x03", [0x0b, 0x55, 0x03, 0x01, 0x04, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
];

/** 调试台里的小提示条（不依赖具体组件库的 Alert） */
function Notice({ tone, text }: { tone: "info" | "ok" | "error"; text: string }) {
  const cls =
    tone === "ok"
      ? "border-success/40 bg-success/10 text-success"
      : tone === "error"
        ? "border-danger/40 bg-danger/10 text-danger"
        : "border-border bg-surface-secondary text-muted";
  return <div className={`mb-2.5 rounded-[10px] border px-3 py-2 text-xs leading-relaxed ${cls}`}>{text}</div>;
}

export function Debug() {
  const [allDevices, setAllDevices] = useState<DeviceInfo[]>([]);
  const [protocols, setProtocols] = useState<ProtocolMeta[]>([]);
  const [selectedKey, setSelectedKey] = useState<string | null>(null);
  const [selectedPath, setSelectedPath] = useState<string | null>(null);
  const [diagnose, setDiagnose] = useState<ProtocolTry[]>([]);
  const [probeResult, setProbeResult] = useState<ProtocolTry | null>(null);
  const [reportIds, setReportIds] = useState<ReportIdProbe[]>([]);
  const [featureDump, setFeatureDump] = useState<{ ok: boolean; data: string; err?: string } | null>(null);
  const [hexInput, setHexInput] = useState("55 65 01");
  const [sendResult, setSendResult] = useState<ProbeResult | null>(null);
  const [busy, setBusy] = useState(false);
  const [loading, setLoading] = useState(true);
  const [protocolId, setProtocolId] = useState<string>("");
  const [msg, setMsg] = useState<string | null>(null);
  const [aulaLog, setAulaLog] = useState<string | null>(null);

  const reload = async () => {
    setLoading(true);
    try {
      const [devs, protos] = await Promise.all([api.enumerateAll(), api.protocols()]);
      setAllDevices(devs);
      setProtocols(protos);
      if (devs.length && !selectedKey) {
        setSelectedKey(devs[0].key);
        setSelectedPath(devs[0].interfaces[0]?.path ?? null);
      }
    } catch (e) {
      setMsg("枚举失败：" + String(e));
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    void reload();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const selected = useMemo(
    () => allDevices.find((d) => d.key === selectedKey) ?? null,
    [allDevices, selectedKey],
  );
  const iface: HidInterface | null = useMemo(() => {
    if (!selected) return null;
    return selected.interfaces.find((i) => i.path === selectedPath) ?? selected.interfaces[0] ?? null;
  }, [selected, selectedPath]);

  const runDiagnose = async () => {
    if (!selectedKey) return;
    setBusy(true);
    setMsg(null);
    try {
      setDiagnose(await api.diagnose(selectedKey));
    } finally {
      setBusy(false);
    }
  };

  const runTry = async (id: string) => {
    if (!selectedKey) return;
    setBusy(true);
    setProtocolId(id);
    try {
      setProbeResult(await api.tryProtocol(selectedKey, id, iface?.path));
    } catch (e) {
      setProbeResult({
        protocol: id,
        name: id,
        ok: false,
        percent: null,
        state: "unknown",
        voltageMv: null,
        detail: String(e),
        raw: [],
        elapsedMs: 0,
      });
    } finally {
      setBusy(false);
    }
  };

  const runCalibrate = async (id: string) => {
    if (!selectedKey) return;
    setBusy(true);
    try {
      const r = await api.calibrate(selectedKey, id, iface?.path);
      setMsg("已标定为「" + r.name + "」，读取到 " + (r.percent ?? "?") + "%");
    } catch (e) {
      setMsg("标定失败：" + String(e));
    } finally {
      setBusy(false);
    }
  };

  const runAulaDiagnose = async () => {
    if (!iface) return;
    setBusy(true);
    try {
      const r: any = await api.aulaDiagnose(iface.path);
      if (r && r.log) {
        const lines = r.log.map(
          (x: any) =>
            x.channel + " cmd=" + x.cmd + " sent=" + x.sent + " -> " +
            (x.replies && x.replies.length ? x.replies.join(" | ") : "(无回复)"),
        );
        setAulaLog(lines.join("\n"));
      } else {
        setAulaLog(String(r?.error ?? "无结果"));
      }
    } catch (e) {
      setAulaLog(String(e));
    } finally {
      setBusy(false);
    }
  };

  const probeIds = async () => {
    if (!iface) return;
    if (!iface.featureLen) {
      setMsg("这个 collection 没有 Feature Report（Feat=0），换一个接口再试");
      return;
    }
    setBusy(true);
    setMsg(null);
    try {
      const list = await api.probeReportIds(iface.path, iface.featureLen);
      setReportIds(list);
      if (list.length === 0) setMsg("4 秒内没有读到可用的 Feature Report");
    } catch (e) {
      setMsg("探测失败：" + String(e));
    } finally {
      setBusy(false);
    }
  };

  const dumpFeature = async (rid: number) => {
    if (!iface) return;
    setBusy(true);
    try {
      const r = await api.readFeature(iface.path, rid, Math.max(iface.featureLen, iface.inputLen, 64), true);
      setFeatureDump({ ok: r.ok, data: hex(r.data), err: r.error ?? undefined });
    } finally {
      setBusy(false);
    }
  };

  const send = async () => {
    if (!iface) return;
    setBusy(true);
    try {
      const bytes = parseHexInput(hexInput);
      const asFeature = iface.featureLen > 0 && bytes.length > iface.outputLen;
      setSendResult(await api.sendProbe(iface.path, hexInput, 600, asFeature));
    } finally {
      setBusy(false);
    }
  };

  const quickSend = async (bytes: number[]) => {
    setHexInput(hex(bytes));
    if (!iface) return;
    setBusy(true);
    try {
      setSendResult(await api.sendProbe(iface.path, hex(bytes), 600, false));
    } finally {
      setBusy(false);
    }
  };

  const firstRid = iface && iface.reportIds.length ? iface.reportIds[0] : 0;
  const nonZeroIds = reportIds.filter((r) => r.nonZero);

  const card = (title: string, extra: React.ReactNode, children: React.ReactNode) => (
    <Card className="mb-3 gap-0 border border-border/60 bg-surface px-3.5 py-3 shadow-none">
      <div className="mb-2.5 flex flex-wrap items-center justify-between gap-2">
        <span className="text-[13px] font-semibold text-foreground">{title}</span>
        <div className="flex flex-wrap items-center gap-1.5">{extra}</div>
      </div>
      {children}
    </Card>
  );

  return (
    <div className="flex h-full flex-col overflow-hidden">
      <div className="flex flex-none items-center justify-between border-b border-border/60 px-4 pb-3 pt-3.5">
        <div>
          <div className="text-[15px] font-semibold leading-tight text-foreground">HID 调试台</div>
          <div className="text-[11px] leading-tight text-muted">
            全部 HID 接口 · Feature Report 转储 · Report ID 探测 · 试发命令 · 手动标定协议
          </div>
        </div>
        <Button size="sm" variant="outline" isDisabled={busy} onPress={() => void reload()}>
          <ArrowPathIcon className="size-4" /> 重新枚举
        </Button>
      </div>

      <div className="flex min-h-0 flex-1 overflow-hidden">
        {/* 设备列表 */}
        <div className="w-[240px] flex-none overflow-y-auto border-r border-border/60">
          <div className="border-b border-border/60 px-3.5 py-2 text-[11px] text-muted">
            设备（{allDevices.length}）
          </div>
          {loading && (
            <div className="p-4">
              <Spinner size="sm" />
            </div>
          )}
          {!loading && allDevices.length === 0 && (
            <EmptyState className="mt-6 px-4 text-center text-xs text-muted">没有 HID 设备</EmptyState>
          )}
          {allDevices.map((d) => {
            const active = d.key === selectedKey;
            return (
              <button
                key={d.key}
                type="button"
                onClick={() => {
                  setSelectedKey(d.key);
                  setSelectedPath(d.interfaces[0]?.path ?? null);
                  setDiagnose([]);
                  setReportIds([]);
                  setFeatureDump(null);
                  setSendResult(null);
                  setProbeResult(null);
                }}
                className={`block w-full cursor-pointer border-b border-border/60 border-l-2 px-3.5 py-2 text-left ${
                  active ? "border-l-accent bg-accent/10" : "border-l-transparent"
                }`}
              >
                <div className="truncate text-[12.5px] font-medium text-foreground">{d.name}</div>
                <div className="truncate text-[11px] text-muted">
                  {u16(d.vendorId)}:{u16(d.productId)} · {d.kind} · {d.interfaces.length} 接口
                </div>
              </button>
            );
          })}
        </div>

        {/* 主区 */}
        <div className="min-h-0 flex-1 overflow-y-auto px-4 pb-10 pt-3.5">
          {msg && (
            <div onClick={() => setMsg(null)} className="cursor-pointer">
              <Notice tone="info" text={msg} />
            </div>
          )}
          {!selected && (
            <EmptyState className="mt-16 px-4 text-center text-xs text-muted">左侧选择一台设备</EmptyState>
          )}
          {selected && (
            <div className="flex flex-col gap-3">
              {/* 接口表 */}
              {card(
                "接口列表",
                <span className="text-[11px] text-muted">{selected.interfaces.length} 个 collection</span>,
                <>
                  <div className="overflow-x-auto">
                    <table className="debug-table">
                      <thead>
                        <tr>
                          <th>Usage</th>
                          <th>接口</th>
                          <th>In</th>
                          <th>Out</th>
                          <th>Feat</th>
                          <th>Report ID</th>
                          <th />
                        </tr>
                      </thead>
                      <tbody>
                        {selected.interfaces.map((i) => (
                          <tr key={i.path} data-active={i.path === iface?.path}>
                            <td className="mono whitespace-nowrap">
                              {u16(i.usagePage)}:{u16(i.usage)}
                            </td>
                            <td>{i.interfaceNumber >= 0 ? i.interfaceNumber : "—"}</td>
                            <td>{i.inputLen}</td>
                            <td>{i.outputLen}</td>
                            <td>{i.featureLen}</td>
                            <td className="mono">
                              {i.reportIds.length
                                ? i.reportIds.map((x) => x.toString(16).padStart(2, "0")).join(",")
                                : "—"}
                            </td>
                            <td>
                              <Button
                                size="sm"
                                variant="ghost"
                                className="h-6 min-w-0 px-1 text-[11px]"
                                onPress={() => setSelectedPath(i.path)}
                              >
                                选中
                              </Button>
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                  {iface && (
                    <div className="mt-2.5 rounded-lg bg-surface-secondary px-2.5 py-1.5">
                      <span className="mono break-all text-[11px] text-muted">{iface.path}</span>
                    </div>
                  )}
                </>,
              )}

              {/* Feature / Report ID */}
              {card(
                "Feature Report 转储 / Report ID 探测",
                <>
                  <Button
                    size="sm"
                    variant="outline"
                    isDisabled={!iface || busy}
                    onPress={() => void probeIds()}
                  >
                    探测 Report ID
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    isDisabled={!iface || busy}
                    onPress={() => void runAulaDiagnose()}
                  >
                    AULA 握手诊断
                  </Button>
                  <Button
                    size="sm"
                    variant="outline"
                    isDisabled={!iface || busy}
                    onPress={() => void dumpFeature(firstRid)}
                  >
                    转储 0x{firstRid.toString(16).padStart(2, "0").toUpperCase()}
                  </Button>
                </>,
                <>
                  {reportIds.length > 0 && (
                    <div className="flex flex-wrap gap-1.5">
                      {nonZeroIds.map((rr) => (
                        <Chip
                          key={rr.reportId}
                          size="sm"
                          variant="soft"
                          color="accent"
                          className="cursor-pointer"
                          onClick={() => void dumpFeature(rr.reportId)}
                        >
                          RID 0x{rr.reportId.toString(16).padStart(2, "0").toUpperCase()}
                        </Chip>
                      ))}
                      {nonZeroIds.length === 0 && (
                        <span className="text-xs text-muted">没有非全零的 Feature Report</span>
                      )}
                    </div>
                  )}
                  {aulaLog && <pre className="hexbox">{aulaLog}</pre>}
                  {featureDump && (
                    <pre className={"hexbox" + (featureDump.ok ? "" : " err")}>
                      {featureDump.ok ? featureDump.data || "(空)" : "读取失败：" + featureDump.err}
                    </pre>
                  )}
                </>,
              )}

              {/* 试发命令 */}
              {card(
                "试发命令",
                <span className="text-[11px] text-muted">HEX，空格分隔</span>,
                <>
                  <div className="flex w-full gap-1.5">
                    <input
                      value={hexInput}
                      onChange={(e) => setHexInput(e.target.value)}
                      placeholder="55 65 01 00 ..."
                      className="mono min-w-0 flex-1 rounded-lg border border-border bg-surface-secondary px-2.5 py-1.5 text-xs text-foreground outline-none focus:border-accent"
                    />
                    <Button
                      size="sm"
                      variant="primary"
                      isDisabled={!iface || busy}
                      onPress={() => void send()}
                    >
                      发送
                    </Button>
                  </div>
                  <div className="mt-2.5 flex flex-wrap items-center gap-1.5">
                    <span className="text-[11px] text-muted">常用：</span>
                    {QUICK.map(([label, bytes]) => (
                      <Chip
                        key={label}
                        size="sm"
                        variant="secondary"
                        className="cursor-pointer"
                        onClick={() => void quickSend(bytes)}
                      >
                        {label}
                      </Chip>
                    ))}
                  </div>
                  {sendResult && (
                    <div className="mt-2.5">
                      <span
                        className={`text-xs ${sendResult.ok ? "text-success" : "text-danger"}`}
                      >
                        {sendResult.ok ? "写入成功" : "写入失败：" + sendResult.error} · {sendResult.elapsedMs}ms
                      </span>
                      <div className="text-[11px] text-muted">发送：{hex(sendResult.sent)}</div>
                      {sendResult.received.length === 0 && (
                        <span className="text-[11px] text-muted">无回复</span>
                      )}
                      {sendResult.received.map((rr, i) => (
                        <pre key={i} className="hexbox">
                          {hex(rr)}
                        </pre>
                      ))}
                    </div>
                  )}
                </>,
              )}

              {/* 协议标定 */}
              {card(
                "协议探测与手动标定",
                <Button
                  size="sm"
                  variant="primary"
                  isDisabled={busy}
                  onPress={() => void runDiagnose()}
                >
                  跑遍所有协议
                </Button>,
                <>
                  <div className="flex flex-wrap gap-1.5">
                    {protocols.map((pr) => (
                      <Chip
                        key={pr.id}
                        size="sm"
                        variant={protocolId === pr.id ? "primary" : "secondary"}
                        color={protocolId === pr.id ? "accent" : "default"}
                        className="cursor-pointer"
                        onClick={() => void runTry(pr.id)}
                      >
                        {pr.name}
                      </Chip>
                    ))}
                  </div>
                  {probeResult && (
                    <div className="mt-2.5">
                      <Notice
                        tone={probeResult.ok ? "ok" : "error"}
                        text={
                          probeResult.ok
                            ? `${probeResult.name}：读到 ${probeResult.percent}% · ${probeResult.elapsedMs}ms`
                            : `${probeResult.name}：${probeResult.detail} · ${probeResult.elapsedMs}ms`
                        }
                      />
                      {probeResult.ok && (
                        <Button
                          size="sm"
                          variant="outline"
                          isDisabled={busy}
                          onPress={() => void runCalibrate(probeResult.protocol)}
                        >
                          标定为该协议
                        </Button>
                      )}
                    </div>
                  )}
                  {diagnose.length > 0 && (
                    <div className="mt-3 overflow-x-auto">
                      <table className="debug-table">
                        <thead>
                          <tr>
                            <th>协议</th>
                            <th>结果</th>
                            <th>电量</th>
                            <th>耗时</th>
                            <th />
                          </tr>
                        </thead>
                        <tbody>
                          {diagnose.map((rec) => (
                            <tr key={rec.protocol} data-ok={rec.ok}>
                              <td className="whitespace-nowrap">{rec.name}</td>
                              <td className="mono">{rec.detail}</td>
                              <td>{rec.percent != null ? rec.percent + "%" : "—"}</td>
                              <td>{rec.elapsedMs}ms</td>
                              <td>
                                {rec.ok && (
                                  <Button
                                    size="sm"
                                    variant="ghost"
                                    className="h-6 min-w-0 px-1 text-[11px]"
                                    isDisabled={busy}
                                    onPress={() => void runCalibrate(rec.protocol)}
                                  >
                                    标定
                                  </Button>
                                )}
                              </td>
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  )}
                </>,
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
