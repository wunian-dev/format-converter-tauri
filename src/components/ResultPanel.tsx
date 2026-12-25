import { motion } from "framer-motion";
import { AlertTriangle, Check, FolderOpen, RotateCcw } from "lucide-react";
import { Button } from "@/components/ui/button";
import { formatDuration, humanSize } from "@/lib/utils";
import type { FinishedPayload } from "@/lib/api";

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div>
      <div className="tabular text-[19px] font-semibold leading-tight text-paper">
        {value}
      </div>
      <div className="mt-0.5 text-[11px] text-paper/48">{label}</div>
    </div>
  );
}

export function ResultPanel({
  result,
  onOpenDir,
  onReset,
  onReveal,
}: {
  result: FinishedPayload;
  onOpenDir: () => void;
  onReset: () => void;
  onReveal: (path: string) => void;
}) {
  const partial = result.failures.length > 0;
  const verb = result.mode === "compress" ? "压缩" : "转换";
  const produced = result.produced.length;

  return (
    <motion.div
      key="result"
      initial={{ opacity: 0, y: 12 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -8 }}
      transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}
      className="relative flex h-full min-h-[440px] flex-col overflow-hidden rounded-card bg-charcoal p-7 text-paper shadow-float"
    >
      <div className="pointer-events-none absolute -right-20 -top-24 h-64 w-64 rounded-full bg-lime/16 blur-[80px]" />

      <div className="relative flex items-start gap-4">
        <motion.div
          initial={{ scale: 0.6, opacity: 0 }}
          animate={{ scale: 1, opacity: 1 }}
          transition={{ type: "spring", stiffness: 340, damping: 20, delay: 0.05 }}
          className={
            partial
              ? "grid h-11 w-11 shrink-0 place-items-center rounded-full bg-[#E8BE6A] text-ink"
              : "grid h-11 w-11 shrink-0 place-items-center rounded-full bg-lime text-ink"
          }
        >
          {partial ? (
            <AlertTriangle size={20} strokeWidth={2.2} />
          ) : (
            <Check size={21} strokeWidth={2.6} />
          )}
        </motion.div>
        <div className="min-w-0">
          <h3 className="text-[20px] font-semibold tracking-[-0.02em]">
            {verb}完成{partial ? "（部分失败）" : ""}
          </h3>
          <p className="mt-1 text-[12.5px] leading-5 text-paper/45">
            成功 {result.success} / {result.total} 个文件 · 耗时{" "}
            {formatDuration(result.elapsedMs)}
            {result.mode === "compress" && result.targetBytes > 0
              ? ` · 目标 ≤ ${humanSize(result.targetBytes)}`
              : ""}
          </p>
        </div>
      </div>

      <div className="relative mt-6 grid grid-cols-4 gap-3 rounded-2xl bg-white/[0.05] px-4 py-3.5">
        <Stat label="文件总数" value={String(result.total)} />
        <Stat label="成功" value={String(result.success)} />
        <Stat label="失败" value={String(result.failures.length)} />
        <Stat label="产出文件" value={String(produced)} />
      </div>

      <div className="relative mt-4 min-h-0 flex-1">
        <div className="flex h-full flex-col rounded-2xl bg-white/[0.035] px-4 py-3.5">
          <div className="flex shrink-0 items-center justify-between text-[10.5px] text-paper/42">
            <span>{partial ? "失败明细" : "产出文件"}</span>
            <span className="tabular">
              {partial ? result.failures.length : produced} 个
            </span>
          </div>
          <div className="mt-2 min-h-0 flex-1 overflow-y-auto pr-1">
            {partial ? (
              <div className="flex flex-col gap-1.5">
                {result.failures.map((failure) => (
                  <div
                    key={`${failure.name}-${failure.reason}`}
                    className="rounded-xl bg-[#E8BE6A]/10 px-3 py-2"
                  >
                    <div className="truncate text-[12px] text-[#EFD39C]">
                      {failure.name}
                    </div>
                    <div className="mt-0.5 text-[11px] leading-[1.6] text-paper/45">
                      {failure.reason}
                    </div>
                  </div>
                ))}
              </div>
            ) : produced === 0 ? (
              <p className="text-[12px] text-paper/40">
                输出目录：{result.outputDir || "与源文件同目录"}
              </p>
            ) : (
              <div className="flex flex-col">
                {result.produced.map((path) => (
                  <button
                    key={path}
                    onClick={() => onReveal(path)}
                    className="flex items-center gap-2 rounded-lg px-1.5 py-1.5 text-left text-[12px] text-paper/55 transition-colors hover:bg-white/[0.05] hover:text-paper"
                  >
                    <Check size={12} className="shrink-0 text-lime/80" />
                    <span className="truncate">{path.replace(/^.*[\\/]/, "")}</span>
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>

      <div className="relative mt-5 flex items-center gap-2">
        <Button variant="lime" size="md" onClick={onOpenDir} className="gap-2">
          <FolderOpen size={15} />
          打开输出目录
        </Button>
        <Button variant="onDark" size="md" onClick={onReset} className="gap-2">
          <RotateCcw size={14} />
          再处理一批
        </Button>
        <span className="ml-auto truncate text-[11px] text-paper/42" title={result.outputDir}>
          {result.outputDir}
        </span>
      </div>
    </motion.div>
  );
}
