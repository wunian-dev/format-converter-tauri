import { Minus, Square, X } from "lucide-react";
import { cn } from "@/lib/utils";
import { isNative } from "@/lib/api";

type WindowAction = "minimize" | "toggle" | "close";

async function run(action: WindowAction) {
  if (!isNative) return;
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  const win = getCurrentWindow();
  if (action === "minimize") await win.minimize();
  else if (action === "toggle") await win.toggleMaximize();
  else await win.close();
}

export function WindowControls() {
  return (
    <div className="flex items-center gap-0.5">
      <button
        aria-label="最小化"
        onClick={() => void run("minimize")}
        className="grid h-8 w-9 place-items-center rounded-lg text-ink/40 transition-colors duration-150 hover:bg-ink/[0.07] hover:text-ink"
      >
        <Minus size={14} strokeWidth={2} />
      </button>
      <button
        aria-label="最大化"
        onClick={() => void run("toggle")}
        className="grid h-8 w-9 place-items-center rounded-lg text-ink/40 transition-colors duration-150 hover:bg-ink/[0.07] hover:text-ink"
      >
        <Square size={11} strokeWidth={2.2} />
      </button>
      <button
        aria-label="关闭"
        onClick={() => void run("close")}
        className={cn(
          "grid h-8 w-9 place-items-center rounded-lg text-ink/40 transition-colors duration-150",
          "hover:bg-[#E5484D] hover:text-white"
        )}
      >
        <X size={15} strokeWidth={2} />
      </button>
    </div>
  );
}
