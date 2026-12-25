import { Info } from "lucide-react";
import { SegmentedNav, type TabKey } from "@/components/SegmentedNav";
import { EnvChips } from "@/components/EnvChips";
import { WindowControls } from "@/components/WindowControls";
import { Button } from "@/components/ui/button";
import type { EnvStatus } from "@/lib/api";

function LogoMark() {
  return (
    <img
      src="/icon.png"
      alt="全能格式转换"
      draggable={false}
      className="h-8 w-8 select-none rounded-[10px] object-contain"
    />
  );
}

export function TitleBar({
  tab,
  onTabChange,
  env,
  version,
  onAbout,
}: {
  tab: TabKey;
  onTabChange: (next: TabKey) => void;
  env: EnvStatus | null;
  version: string;
  onAbout: () => void;
}) {
  return (
    <header className="flex h-14 shrink-0 items-center gap-4 pl-4 pr-2">
      <div
        data-tauri-drag-region
        className="flex min-w-0 items-center gap-2.5"
      >
        <LogoMark />
        <div data-tauri-drag-region className="flex items-baseline gap-2">
          <span className="text-[13.5px] font-semibold tracking-[-0.01em] text-ink">
            全能格式转换
          </span>
          <span className="tabular rounded-full border border-ink/12 px-1.5 py-[1px] text-[10.5px] text-ink/45">
            V{version}
          </span>
        </div>
      </div>

      <div className="ml-1">
        <SegmentedNav value={tab} onChange={onTabChange} />
      </div>

      <div data-tauri-drag-region className="h-full flex-1" />

      <div className="flex items-center gap-2">
        <EnvChips env={env} />
        <Button
          variant="ghost"
          size="icon"
          aria-label="关于本软件"
          onClick={onAbout}
          className="text-ink/45"
        >
          <Info size={16} />
        </Button>
        <span className="mx-0.5 h-4 w-px bg-ink/10" />
        <WindowControls />
      </div>
    </header>
  );
}
