import { useEffect, useState } from "react";
import { motion } from "framer-motion";
import { TitleBar } from "@/components/TitleBar";
import { StatusBar } from "@/components/StatusBar";
import { AboutDialog } from "@/components/AboutDialog";
import { TooltipProvider } from "@/components/ui/tooltip";
import { ConvertView } from "@/views/ConvertView";
import { GuideView } from "@/views/GuideView";
import type { TabKey } from "@/components/SegmentedNav";
import { useConverter } from "@/hooks/useConverter";
import { isNative } from "@/lib/api";

export default function App() {
  const converter = useConverter();
  const [tab, setTab] = useState<TabKey>(() =>
    new URLSearchParams(window.location.search).get("tab") === "guide" ? "guide" : "convert"
  );
  const [aboutOpen, setAboutOpen] = useState(false);
  const [dragging, setDragging] = useState(false);

  const { addPaths, running, info, env } = converter;

  useEffect(() => {
    if (!isNative) return;
    let dispose: (() => void) | undefined;
    let alive = true;
    void (async () => {
      const { getCurrentWindow } = await import("@tauri-apps/api/window");
      const un = await getCurrentWindow().onDragDropEvent((event) => {
        const payload = event.payload;
        if (payload.type === "enter" || payload.type === "over") {
          setDragging(true);
        } else if (payload.type === "leave") {
          setDragging(false);
        } else if (payload.type === "drop") {
          setDragging(false);
          if (running) return;
          setTab("convert");
          void addPaths(payload.paths);
        }
      });
      if (alive) dispose = un;
      else un();
    })();
    return () => {
      alive = false;
      dispose?.();
    };
  }, [addPaths, running]);

  return (
    <TooltipProvider delayDuration={320} skipDelayDuration={120}>
      <div className="flex h-screen flex-col overflow-hidden bg-ground">
        <TitleBar
          tab={tab}
          onTabChange={setTab}
          env={env}
          version={info?.version ?? "3.0.0"}
          onAbout={() => setAboutOpen(true)}
        />

        <main className="relative min-h-0 flex-1 px-3.5 pb-0.5">
          <div className="relative flex h-full min-h-0 flex-col overflow-hidden rounded-panel bg-[linear-gradient(178deg,#DFE9F7_0%,#E3E8F0_38%,#EEEBE3_100%)] shadow-float">
            <div className="pointer-events-none absolute inset-x-0 top-0 h-44 bg-gradient-to-b from-white/38 to-transparent" />
            <div className="pointer-events-none absolute -left-24 top-10 h-56 w-56 rounded-full bg-white/40 blur-3xl" />

            <div className="relative flex min-h-0 flex-1 flex-col px-6 pb-3 pt-4">
              <motion.div
                key={tab}
                initial={{ opacity: 0, y: 8 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.26, ease: [0.22, 1, 0.36, 1] }}
                className="min-h-0 flex-1"
              >
                {tab === "convert" ? (
                  <ConvertView converter={converter} dragging={dragging} />
                ) : (
                  <GuideView onGoConvert={() => setTab("convert")} />
                )}
              </motion.div>
            </div>

            {dragging && (
              <div className="pointer-events-none absolute inset-3 z-30 grid place-items-center rounded-[24px] border-2 border-lime-deep/70 bg-lime/[0.07]">
                <div className="rounded-full bg-charcoal px-4 py-2 text-[12.5px] font-medium text-paper shadow-float">
                  松手即可加入队列
                </div>
              </div>
            )}
          </div>
        </main>

        <StatusBar info={info} />
        <AboutDialog open={aboutOpen} onOpenChange={setAboutOpen} info={info} />
      </div>
    </TooltipProvider>
  );
}
