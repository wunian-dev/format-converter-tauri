import type { ReactNode } from "react";
import { AnimatePresence, motion } from "framer-motion";
import {
  ArrowRight,
  Folder,
  Loader2,
  Sparkles,
} from "lucide-react";
import { Button } from "@/components/ui/button";
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from "@/components/ui/select";
import { Tooltip } from "@/components/ui/tooltip";
import { cn, humanSize } from "@/lib/utils";
import type { FormatOption, Mode } from "@/lib/api";

const PRESETS: Array<{ value: string; unit: string }> = [
  { value: "500", unit: "KB" },
  { value: "1", unit: "MB" },
  { value: "2", unit: "MB" },
  { value: "5", unit: "MB" },
  { value: "10", unit: "MB" },
];

function SectionLabel({
  children,
  aside,
}: {
  children: ReactNode;
  aside?: ReactNode;
}) {
  return (
    <div className="mb-2 flex items-baseline justify-between gap-2">
      <span className="text-[11.5px] font-medium text-ink/42">{children}</span>
      {aside ? <span className="text-[11px] text-ink/45">{aside}</span> : null}
    </div>
  );
}

export function SettingsPanel({
  mode,
  onModeChange,
  formats,
  format,
  onFormatChange,
  targetValue,
  targetUnit,
  targetBytes,
  onTargetValueChange,
  onTargetUnitChange,
  outputDir,
  onPickDir,
  onOpenDir,
  count,
  onStart,
  running,
}: {
  mode: Mode;
  onModeChange: (next: Mode) => void;
  formats: FormatOption[];
  format: string;
  onFormatChange: (next: string) => void;
  targetValue: string;
  targetUnit: string;
  targetBytes: number;
  onTargetValueChange: (next: string) => void;
  onTargetUnitChange: (next: string) => void;
  outputDir: string;
  onPickDir: () => void;
  onOpenDir: () => void;
  count: number;
  onStart: () => void;
  running: boolean;
}) {
  const active = formats.find((option) => option.format === format);
  const canStart =
    count > 0 && Boolean(format) && (mode === "convert" || targetBytes > 0);

  return (
    <aside className="flex h-full min-h-0 flex-col gap-5 overflow-y-auto rounded-card border border-white/75 bg-white/78 p-5 shadow-float backdrop-blur-[6px]">
      <div>
        <SectionLabel>输出模式</SectionLabel>
        <div className="grid grid-cols-2 gap-1 rounded-full bg-ink/[0.06] p-1">
          {[
            { key: "convert" as Mode, label: "格式转换" },
            { key: "compress" as Mode, label: "压到指定大小" },
          ].map((item) => {
            const selected = item.key === mode;
            return (
              <button
                key={item.key}
                onClick={() => onModeChange(item.key)}
                className={cn(
                  "relative h-8 rounded-full text-[12.5px] font-medium transition-colors duration-200",
                  selected ? "text-ink" : "text-ink/50 hover:text-ink/75"
                )}
              >
                {selected && (
                  <motion.span
                    layoutId="mode-pill"
                    transition={{ type: "spring", stiffness: 430, damping: 34 }}
                    className="absolute inset-0 rounded-full bg-white shadow-lift"
                  />
                )}
                <span className="relative">{item.label}</span>
              </button>
            );
          })}
        </div>
      </div>

      <div>
        <SectionLabel
          aside={
            active
              ? `.${active.format}`
              : count === 0
                ? "先添加文件"
                : "无共同格式"
          }
        >
          输出格式
        </SectionLabel>
        {formats.length === 0 ? (
          <div className="rounded-2xl border border-dashed border-ink/12 px-3 py-5 text-center text-[12px] text-ink/40">
            {count === 0
              ? "添加文件后这里会列出可用格式"
              : mode === "compress"
                ? "当前文件不支持按大小压缩（仅图片 / 音视频）"
                : "所选文件没有共同可用的目标格式"}
          </div>
        ) : (
          <div className="grid max-h-[158px] grid-cols-3 gap-1.5 overflow-y-auto pr-1">
            {formats.map((option) => {
              const selected = option.format === format;
              return (
                <Tooltip
                  key={option.format}
                  label={
                    <span>
                      {option.description || option.group}
                      <br />
                      {option.group}
                    </span>
                  }
                >
                  <button
                    onClick={() => onFormatChange(option.format)}
                    className={cn(
                      "tabular h-8 rounded-xl border text-[12px] font-medium transition-[background-color,color,border-color] duration-150",
                      selected
                        ? "border-ink bg-ink text-lime"
                        : "border-ink/10 bg-white/60 text-ink/65 hover:border-ink/25 hover:text-ink"
                    )}
                  >
                    .{option.format}
                  </button>
                </Tooltip>
              );
            })}
          </div>
        )}
        {active && (
          <p className="mt-2 text-[11.5px] leading-5 text-ink/40">
            {active.description || active.group}
          </p>
        )}
      </div>

      <AnimatePresence initial={false}>
        {mode === "compress" && (
          <motion.div
            key="compress"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: "auto", opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={{ duration: 0.26, ease: [0.22, 1, 0.36, 1] }}
            className="overflow-hidden"
          >
            <SectionLabel aside={targetBytes > 0 ? `= ${humanSize(targetBytes)}` : "请输入数值"}>
              目标大小
            </SectionLabel>
            <div className="flex items-center gap-2">
              <input
                value={targetValue}
                onChange={(event) => onTargetValueChange(event.target.value)}
                inputMode="decimal"
                className="tabular h-10 flex-1 rounded-2xl border border-ink/10 bg-white/70 px-3.5 text-[13.5px] transition-colors focus:border-ink/30"
                placeholder="2.0"
              />
              <Select value={targetUnit} onValueChange={onTargetUnitChange}>
                <SelectTrigger className="w-[86px]">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {["KB", "MB", "GB"].map((unit) => (
                    <SelectItem key={unit} value={unit}>
                      {unit}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="mt-2 flex flex-wrap gap-1.5">
              {PRESETS.map((preset) => {
                const selected =
                  Number.parseFloat(targetValue) === Number.parseFloat(preset.value) &&
                  targetUnit === preset.unit;
                return (
                  <button
                    key={`${preset.value}${preset.unit}`}
                    onClick={() => {
                      onTargetValueChange(preset.value);
                      onTargetUnitChange(preset.unit);
                    }}
                    className={cn(
                      "tabular h-7 rounded-full border px-2.5 text-[11.5px] transition-colors",
                      selected
                        ? "border-lime-deep bg-lime/25 text-ink"
                        : "border-ink/10 bg-white/55 text-ink/55 hover:border-ink/25 hover:text-ink"
                    )}
                  >
                    {preset.value}
                    {preset.unit}
                  </button>
                );
              })}
            </div>
            <p className="mt-2.5 text-[11px] leading-[1.7] text-ink/40">
              图片自动寻找「不超过目标大小的最高画质」，必要时降低分辨率；
              视频按目标体积反推码率做双通道编码；源文件未超标则直接复制。
            </p>
          </motion.div>
        )}
      </AnimatePresence>

      <div>
        <SectionLabel aside={outputDir ? undefined : "默认与源文件同目录"}>
          输出位置
        </SectionLabel>
        <div className="flex h-10 items-center gap-2 rounded-2xl border border-ink/10 bg-white/70 pl-3 pr-1.5 transition-colors hover:border-ink/20">
          <Folder size={14} className="shrink-0 text-ink/45" />
          <button
            onClick={onPickDir}
            className="min-w-0 flex-1 truncate text-left text-[12.5px] text-ink/65"
            title={outputDir || "与源文件同目录"}
          >
            {outputDir || "与源文件同目录"}
          </button>
          {outputDir ? (
            <button
              onClick={onOpenDir}
              className="h-7 shrink-0 rounded-full px-2 text-[11.5px] text-ink/50 transition-colors hover:bg-ink/[0.06] hover:text-ink"
            >
              打开
            </button>
          ) : null}
          <button
            onClick={onPickDir}
            className="h-7 shrink-0 rounded-full px-2 text-[11.5px] text-ink/55 transition-colors hover:bg-ink/[0.06] hover:text-ink"
          >
            更改
          </button>
        </div>
      </div>

      <div className="mt-auto space-y-2 pt-3">
        <Button
          variant="lime"
          size="lg"
          onClick={onStart}
          disabled={!canStart || running}
          className="h-12 w-full justify-between pl-5 pr-2 text-[14px]"
        >
          <span className="flex items-center gap-2">
            {running ? (
              <Loader2 size={16} className="animate-spin" />
            ) : (
              <Sparkles size={15} className="opacity-70" />
            )}
            {running
              ? "正在处理…"
              : mode === "compress"
                ? "开始压缩"
                : "开始批量转换"}
            {!running && count > 0 ? (
              <span className="text-[12px] font-normal text-ink/55">
                {count} 个文件
              </span>
            ) : null}
          </span>
          <span
            className={cn(
              "grid h-8 w-8 place-items-center rounded-full transition-colors",
              canStart && !running ? "bg-ink text-lime" : "bg-ink/10 text-ink/30"
            )}
          >
            <ArrowRight size={15} strokeWidth={2.2} />
          </span>
        </Button>
        <p className="text-center text-[11px] text-ink/48">
          全部在本地完成 · 不上传任何文件
        </p>
      </div>
    </aside>
  );
}
