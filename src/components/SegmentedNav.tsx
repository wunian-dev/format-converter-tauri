import { motion } from "framer-motion";
import { cn } from "@/lib/utils";

export type TabKey = "convert" | "guide";

const TABS: Array<{ key: TabKey; label: string }> = [
  { key: "convert", label: "转换工作台" },
  { key: "guide", label: "使用说明" },
];

export function SegmentedNav({
  value,
  onChange,
}: {
  value: TabKey;
  onChange: (next: TabKey) => void;
}) {
  return (
    <div className="flex items-center gap-0.5 rounded-full bg-charcoal p-1">
      {TABS.map((tab) => {
        const active = tab.key === value;
        return (
          <button
            key={tab.key}
            onClick={() => onChange(tab.key)}
            className={cn(
              "relative h-7 rounded-full px-3.5 text-[12.5px] font-medium transition-colors duration-200",
              active ? "text-ink" : "text-paper/60 hover:text-paper/90"
            )}
          >
            {active && (
              <motion.span
                layoutId="nav-pill"
                transition={{ type: "spring", stiffness: 420, damping: 34 }}
                className="absolute inset-0 rounded-full bg-lime"
              />
            )}
            <span className="relative">{tab.label}</span>
          </button>
        );
      })}
    </div>
  );
}
