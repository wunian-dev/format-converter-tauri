import { AnimatePresence, motion } from "framer-motion";
import { Plus, X } from "lucide-react";
import { ScrollArea } from "@/components/ui/scroll-area";
import { categoryGlyph, cn } from "@/lib/utils";
import type { FileEntry, Mode } from "@/lib/api";

export function FileQueue({
  entries,
  format,
  mode,
  selected,
  onToggle,
  onRemove,
  onRemoveSelected,
  onClear,
  onReveal,
  onAdd,
  totalSize,
}: {
  entries: FileEntry[];
  format: string;
  mode: Mode;
  selected: Set<string>;
  onToggle: (path: string) => void;
  onRemove: (path: string) => void;
  onRemoveSelected: () => void;
  onClear: () => void;
  onReveal: (path: string) => void;
  onAdd: () => void;
  totalSize: string;
}) {
  return (
    <motion.div
      key="queue"
      initial={{ opacity: 0, y: 10 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -8 }}
      transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }}
      className="relative flex h-full min-h-0 flex-col overflow-hidden rounded-card bg-charcoal text-paper shadow-float"
    >
      <svg
        viewBox="0 0 24 24"
        aria-hidden
        className="pointer-events-none absolute -bottom-16 -right-16 h-64 w-64 text-lime/[0.05]"
        fill="none"
        stroke="currentColor"
        strokeWidth="1.4"
      >
        <path d="M12 2v20M2 12h20M4.5 4.5l15 15M19.5 4.5l-15 15" />
      </svg>

      <div className="flex items-center gap-2.5 px-5 pb-3 pt-4">
        <span className="text-[12px] text-paper/45">待处理</span>
        <span className="tabular rounded-full bg-lime px-2 py-[1px] text-[11.5px] font-semibold text-ink">
          {entries.length}
        </span>
        <span className="tabular text-[11.5px] text-paper/48">{totalSize}</span>

        <div className="ml-auto flex items-center gap-1">
          <button
            onClick={onRemoveSelected}
            disabled={selected.size === 0}
            className="h-7 rounded-full px-2.5 text-[11.5px] text-paper/55 transition-colors hover:bg-white/10 hover:text-paper disabled:pointer-events-none disabled:opacity-35"
          >
            移除选中{selected.size > 0 ? `（${selected.size}）` : ""}
          </button>
          <button
            onClick={onClear}
            className="h-7 rounded-full px-2.5 text-[11.5px] text-paper/55 transition-colors hover:bg-white/10 hover:text-paper"
          >
            清空
          </button>
        </div>
      </div>

      <ScrollArea className="min-h-0 flex-1">
        <div className="flex flex-col gap-0.5 px-2 pb-2">
          <AnimatePresence initial={false}>
            {entries.map((entry) => {
              const active = selected.has(entry.path);
              return (
                <motion.div
                  key={entry.path}
                  layout="position"
                  initial={{ opacity: 0, y: 8 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, x: -12 }}
                  transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}
                  onClick={() => onToggle(entry.path)}
                  onDoubleClick={() => onReveal(entry.path)}
                  className={cn(
                    "group relative flex cursor-default items-center gap-3 rounded-2xl px-3 py-2.5 transition-colors duration-150",
                    active ? "bg-white/[0.07]" : "hover:bg-white/[0.04]"
                  )}
                >
                  {active && (
                    <span className="absolute left-0 top-1/2 h-6 w-[3px] -translate-y-1/2 rounded-full bg-lime" />
                  )}
                  <div className="tabular grid h-9 w-9 shrink-0 place-items-center rounded-xl bg-white/[0.06] text-[9px] font-semibold tracking-[0.06em] text-lime/85">
                    {categoryGlyph(entry.category)}
                  </div>
                  <div className="min-w-0 flex-1">
                    <div className="truncate text-[13px] text-paper/90">
                      {entry.name}
                    </div>
                    <div className="mt-0.5 flex items-center gap-1.5 truncate text-[11px] text-paper/50">
                      <span className="tabular">{entry.sizeHuman}</span>
                      <span className="text-paper/20">·</span>
                      <span>{entry.categoryLabel}</span>
                      {entry.note && (
                        <>
                          <span className="text-paper/20">·</span>
                          <span className="text-[#E2C07A]">{entry.note}</span>
                        </>
                      )}
                    </div>
                  </div>
                  <span className="tabular hidden rounded-full bg-white/[0.06] px-2 py-0.5 text-[10.5px] text-paper/50 sm:inline">
                    {mode === "compress" ? "→ " : ""}.{format}
                  </span>
                  <button
                    aria-label={`移除 ${entry.name}`}
                    onClick={(event) => {
                      event.stopPropagation();
                      onRemove(entry.path);
                    }}
                    className="grid h-7 w-7 place-items-center rounded-full text-paper/30 opacity-0 transition-[opacity,background-color,color] duration-150 hover:bg-white/10 hover:text-paper group-hover:opacity-100"
                  >
                    <X size={14} />
                  </button>
                </motion.div>
              );
            })}
          </AnimatePresence>
          <button
            onClick={onAdd}
            className="mt-1.5 flex w-full items-center justify-center gap-1.5 rounded-2xl border border-dashed border-white/12 py-3 text-[11.5px] text-paper/48 transition-colors duration-150 hover:border-white/25 hover:text-paper/70"
          >
            <Plus size={13} strokeWidth={2.2} />
            继续添加文件
          </button>
        </div>
      </ScrollArea>

      <div className="flex items-center justify-between px-5 py-2.5 text-[11px] text-paper/48">
        <span>同名文件自动加序号，绝不覆盖源文件</span>
        <span>双击可定位文件</span>
      </div>
    </motion.div>
  );
}
