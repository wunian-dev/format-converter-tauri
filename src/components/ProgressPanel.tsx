import { motion } from "framer-motion";
import { Check, Clock3, Loader2, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { ScrollArea } from "@/components/ui/scroll-area";
import { categoryGlyph, cn } from "@/lib/utils";
import type { FileEntry, Mode, ProgressPayload } from "@/lib/api";

export function ProgressPanel({
  progress,
  entries,
  mode,
  onCancel,
}: {
  progress: ProgressPayload | null;
  entries: FileEntry[];
  mode: Mode;
  onCancel: () => void;
}) {
  const overall = Math.max(0, Math.min(100, Math.round(progress?.overall ?? 0)));
  const filePercent = Math.max(0, Math.min(100, Math.round(progress?.filePercent ?? 0)));
  const current = progress?.fileIndex ?? 0;
  const total = progress?.fileTotal || entries.length;
  const done = Math.max(0, Math.min(current - 1, total));

  return (
    <motion.div
      key="progress"
      initial={{ opacity: 0, y: 12 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -8 }}
      transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}
      className="relative flex h-full min-h-[440px] flex-col overflow-hidden rounded-card bg-charcoal p-7 text-paper shadow-float"
    >
      <div className="pointer-events-none absolute -right-24 -top-28 h-72 w-72 rounded-full bg-lime/20 blur-[90px]" />
      <div className="pointer-events-none absolute -bottom-32 -left-20 h-72 w-72 rounded-full bg-[#6F8BA8]/20 blur-[90px]" />

      <div className="relative flex items-center gap-2.5">
        <span className="flex h-6 items-center gap-1.5 rounded-full bg-white/10 px-2.5 text-[11.5px] text-paper/70">
          <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-lime" />
          {mode === "compress" ? "正在压缩" : "正在转换"}
        </span>
        <span className="tabular text-[11.5px] text-paper/40">
          {Math.min(Math.max(current, 1), Math.max(total, 1))} / {total || "—"}
        </span>
        <span className="tabular ml-auto text-[11px] text-paper/42">
          已完成 {done} 个
        </span>
      </div>

      <div className="relative mt-5">
        <div className="flex items-end gap-2.5">
          <span className="tabular text-[64px] font-semibold leading-[0.9] tracking-[-0.05em] text-paper">
            {overall}
          </span>
          <span className="mb-1.5 text-[18px] font-medium text-paper/40">%</span>
          <span className="mb-2 ml-auto truncate text-[11.5px] text-paper/48">
            {progress?.message || "正在初始化转换器..."}
          </span>
        </div>
        <div className="mt-4">
          <Progress value={overall} className="h-2 bg-white/10" indicatorClassName="bg-lime" />
        </div>
      </div>

      <div className="relative mt-5 min-h-0 flex-1 rounded-2xl bg-white/[0.04] p-2">
        <ScrollArea className="h-full">
          <div className="flex flex-col gap-0.5 pr-1">
            {entries.map((entry, index) => {
              const status =
                index < current - 1 ? "done" : index === current - 1 ? "active" : "pending";
              return (
                <div
                  key={entry.path}
                  className={cn(
                    "relative flex items-center gap-2.5 rounded-xl px-2.5 py-2 transition-colors",
                    status === "active" && "bg-white/[0.07]"
                  )}
                >
                  {status === "active" && (
                    <span className="absolute left-0 top-1/2 h-5 w-[2px] -translate-y-1/2 rounded-full bg-lime" />
                  )}
                  <div
                    className={cn(
                      "tabular grid h-7 w-7 shrink-0 place-items-center rounded-lg text-[8.5px] font-semibold tracking-[0.05em]",
                      status === "active"
                        ? "bg-lime text-ink"
                        : "bg-white/[0.06] text-lime/70"
                    )}
                  >
                    {categoryGlyph(entry.category)}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center justify-between gap-2">
                      <span
                        className={cn(
                          "truncate text-[12px]",
                          status === "pending" ? "text-paper/40" : "text-paper/85"
                        )}
                      >
                        {entry.name}
                      </span>
                      <span className="tabular shrink-0 text-[10.5px] text-paper/48">
                        {status === "done"
                          ? "已完成"
                          : status === "active"
                            ? `${filePercent}%`
                            : entry.sizeHuman}
                      </span>
                    </div>
                    {status === "active" && (
                      <Progress
                        value={filePercent}
                        className="mt-1.5 h-1 bg-white/10"
                        indicatorClassName="bg-white/65"
                      />
                    )}
                  </div>
                  <span className="shrink-0">
                    {status === "done" ? (
                      <Check size={13} className="text-lime/80" strokeWidth={2.6} />
                    ) : status === "active" ? (
                      <Loader2 size={13} className="animate-spin text-lime/80" />
                    ) : (
                      <Clock3 size={12} className="text-paper/20" />
                    )}
                  </span>
                </div>
              );
            })}
          </div>
        </ScrollArea>
      </div>

      <div className="relative mt-4 flex items-center justify-between">
        <span className="text-[11px] text-paper/42">
          可随时取消，已完成的文件会保留
        </span>
        <Button variant="onDark" size="sm" onClick={onCancel}>
          <X size={13} />
          取消任务
        </Button>
      </div>
    </motion.div>
  );
}
