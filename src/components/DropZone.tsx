import { motion } from "framer-motion";
import { ArrowUpRight, Loader2, Plus } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

const CATEGORIES = [
  "图片",
  "音视频",
  "PDF",
  "Word / Excel / PPT",
  "文本 / 表格",
  "压缩包",
];

export function DropZone({
  dragging,
  loading,
  onPick,
}: {
  dragging: boolean;
  loading: boolean;
  onPick: () => void;
}) {
  return (
    <motion.div
      key="dropzone"
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -8 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className={cn(
        "relative flex h-full min-h-[440px] flex-col items-center justify-center overflow-hidden rounded-card border bg-white/55 px-10 text-center shadow-float transition-[border-color,background-color,box-shadow,transform] duration-300 ease-swift",
        dragging
          ? "scale-[1.005] border-lime-deep/60 bg-lime/[0.14] shadow-[0_0_0_4px_rgba(214,249,74,0.35)]"
          : "border-white/70"
      )}
    >
      <div className="pointer-events-none absolute -left-16 -top-24 h-64 w-64 rounded-full bg-white/60 blur-3xl" />
      <div className="pointer-events-none absolute -bottom-28 right-0 h-72 w-72 rounded-full bg-[#CBD9EC]/40 blur-3xl" />

      <motion.div
        animate={dragging ? { scale: 1.08 } : { scale: 1 }}
        transition={{ type: "spring", stiffness: 300, damping: 22 }}
        className="relative grid h-16 w-16 place-items-center rounded-[22px] bg-lime text-ink shadow-[0_10px_24px_-12px_rgba(120,150,20,0.65)]"
      >
        <ArrowUpRight
          size={26}
          strokeWidth={1.9}
          className="-rotate-45"
        />
        <span className="absolute inset-0 rounded-[22px] ring-1 ring-inset ring-white/50" />
      </motion.div>

      <h2 className="relative mt-7 text-[27px] font-semibold tracking-[-0.025em] text-ink">
        {dragging ? "松手即可加入队列" : "把文件拖到这里"}
      </h2>
      <p className="relative mt-2.5 max-w-[400px] text-[13px] leading-6 text-ink/55">
        图片、音视频、PDF、Office 文档、文本与表格都能处理，
        <br />
        可以一次拖入多个文件，批量完成转换。
      </p>

      <div className="relative mt-7 flex items-center gap-2.5">
        <Button variant="lime" size="lg" onClick={onPick} disabled={loading}>
          {loading ? (
            <Loader2 size={16} className="animate-spin" />
          ) : (
            <Plus size={16} strokeWidth={2.2} />
          )}
          选择文件
        </Button>
        <span className="text-[11.5px] text-ink/40">或直接拖拽 · 全部在本地完成</span>
      </div>

      <div className="relative mt-9 flex flex-wrap items-center justify-center gap-1.5">
        {CATEGORIES.map((label) => (
          <span
            key={label}
            className="rounded-full border border-ink/8 bg-white/60 px-2.5 py-1 text-[11.5px] text-ink/55"
          >
            {label}
          </span>
        ))}
      </div>
    </motion.div>
  );
}
