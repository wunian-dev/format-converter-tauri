import { useState } from "react";
import { motion } from "framer-motion";
import { ArrowLeft, ArrowRight, Check, FileVideo, Image as ImageIcon, Lightbulb, Music, FileText } from "lucide-react";
import { Button } from "@/components/ui/button";
import { cn } from "@/lib/utils";

type Page = {
  title: string;
  lead: string;
  points: string[];
  tip: string;
  caption: string;
  demo: "files" | "formats" | "progress" | "target";
};

const PAGES: Page[] = [
  {
    title: "把文件拖进来",
    lead: "整个窗口都是投放区。拖入一批文件，或点「选择文件」逐个添加，重复文件会自动去重。",
    points: [
      "支持图片、音视频、PDF、Office 文档、文本与表格共 60+ 格式",
      "单个文件几百 MB 也没问题，转换时多文件并行处理",
      "双击列表里的文件可以直接在资源管理器中定位",
    ],
    tip: "拖拽不需要对准虚线框，落在窗口任意位置都会加入队列。",
    caption: "同一路径重复拖入会被忽略，不会重复处理",
    demo: "files",
  },
  {
    title: "选一个目标格式",
    lead: "格式列表只显示「当前所有文件都支持」的交集，避免选完才发现某个文件转不了。",
    points: [
      "图片可输出 PNG / JPG / WebP / AVIF / TIFF / BMP / ICO / PDF",
      "音视频由 FFmpeg 处理，视频还能直接导出 GIF 动图",
      "PDF 可拆成图片、提取文本，或转成 Word / Excel",
    ],
    tip: "混合类型没有共同格式时，按类型分批转换，或统一转成 PDF 再处理。",
    caption: "选中格式后下方会给出该格式的适用说明",
    demo: "formats",
  },
  {
    title: "开始批量转换",
    lead: "转换由后台线程池并行执行，进度实时回传；随时可以取消，已完成的文件会保留。",
    points: [
      "同名文件自动追加序号，绝不覆盖源文件",
      "每个文件都有独立的进度与失败原因，不会静默跳过",
      "完成后可一键打开输出目录",
    ],
    tip: "处理大文件时可以先去做别的事，任务完成会自动切到结果页。",
    caption: "总进度按文件数加权，当前文件单独显示",
    demo: "progress",
  },
  {
    title: "压到指定大小",
    lead: "「不超过 2 MB」这类硬性要求，用目标大小而不是固定画质档位来解决。",
    points: [
      "图片：二分搜索最高可用画质，必要时逐级降低分辨率",
      "视频：按目标体积反推码率，双通道编码并按实测体积收敛",
      "音频：目标大小直接换算恒定码率，源文件未超标则原样复制",
    ],
    tip: "目标值要小于源文件体积，否则会直接复制原文件、不做有损压缩。",
    caption: "试编码在内存中完成，达标之后才写入磁盘",
    demo: "target",
  },
];

function DemoFiles() {
  const rows = [
    { icon: <ImageIcon size={14} />, name: "产品主图.png", meta: "2.4 MB · 图片", tag: "IMG" },
    { icon: <FileVideo size={14} />, name: "宣传片.mp4", meta: "128 MB · 视频", tag: "VID" },
    { icon: <Music size={14} />, name: "配乐.flac", meta: "36 MB · 音频", tag: "AUD" },
    { icon: <FileText size={14} />, name: "报价单.pdf", meta: "860 KB · PDF", tag: "PDF" },
  ];
  return (
    <div className="flex flex-col gap-1.5">
      {rows.map((row, index) => (
        <motion.div
          key={row.name}
          initial={{ opacity: 0, y: 8 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.06 * index, duration: 0.28 }}
          className="flex items-center gap-3 rounded-2xl bg-white/[0.055] px-3 py-3"
        >
          <div className="grid h-8 w-8 place-items-center rounded-xl bg-white/[0.06] text-[9px] font-semibold tracking-[0.06em] text-lime/80">
            {row.tag}
          </div>
          <div className="min-w-0 flex-1">
            <div className="truncate text-[12.5px] text-paper/85">{row.name}</div>
            <div className="text-[10.5px] text-paper/48">{row.meta}</div>
          </div>
          <span className="text-paper/25">{row.icon}</span>
        </motion.div>
      ))}
    </div>
  );
}

function DemoFormats() {
  const formats = ["png", "jpg", "webp", "avif", "pdf", "gif", "tiff", "ico", "bmp"];
  return (
    <div className="grid grid-cols-3 gap-2">
      {formats.map((item, index) => (
        <motion.div
          key={item}
          initial={{ opacity: 0, scale: 0.94 }}
          animate={{ opacity: 1, scale: 1 }}
          transition={{ delay: 0.04 * index, duration: 0.22 }}
          className={cn(
            "tabular grid h-11 place-items-center rounded-xl text-[12.5px]",
            item === "webp"
              ? "bg-lime font-semibold text-ink"
              : "bg-white/[0.055] text-paper/60"
          )}
        >
          .{item}
        </motion.div>
      ))}
      <div className="col-span-3 mt-1 rounded-xl bg-white/[0.04] px-3 py-2 text-[10.5px] leading-relaxed text-paper/48">
        只列出 4 个文件都支持的格式 · 如需更多请分批转换
      </div>
    </div>
  );
}

function DemoProgress() {
  return (
    <div>
      <div className="flex items-end gap-2">
        <span className="tabular text-[54px] font-semibold leading-none tracking-[-0.04em]">62</span>
        <span className="mb-1 text-[15px] text-paper/40">%</span>
      </div>
      <div className="mt-4 h-2 overflow-hidden rounded-full bg-white/10">
        <motion.div
          initial={{ width: "8%" }}
          animate={{ width: "62%" }}
          transition={{ duration: 1.1, ease: [0.22, 1, 0.36, 1] }}
          className="h-full rounded-full bg-lime"
        />
      </div>
      <div className="mt-5 rounded-2xl bg-white/[0.055] p-3.5">
        <div className="flex items-center justify-between text-[11.5px] text-paper/70">
          <span>宣传片.mp4</span>
          <span className="tabular text-paper/40">3 / 4</span>
        </div>
        <div className="mt-2.5 h-1 overflow-hidden rounded-full bg-white/10">
          <div className="h-full w-[82%] rounded-full bg-white/60" />
        </div>
        <div className="mt-2 text-[10.5px] text-paper/48">转码中... 48s / 58s</div>
      </div>
    </div>
  );
}

function DemoTarget() {
  return (
    <div>
      <div className="flex items-center justify-between rounded-2xl bg-white/[0.055] px-3.5 py-3">
        <div>
          <div className="text-[10.5px] text-paper/48">目标大小</div>
          <div className="tabular mt-1 text-[20px] font-semibold">2.0 MB</div>
        </div>
        <span className="rounded-full bg-lime px-2.5 py-1 text-[10.5px] font-semibold text-ink">
          ≤ 2 MB
        </span>
      </div>
      <div className="mt-3 space-y-1.5">
        {[
          { label: "画质 92 · 原分辨率", value: 84, ok: false },
          { label: "画质 78 · 90% 尺寸", value: 62, ok: true },
          { label: "画质 64 · 80% 尺寸", value: 44, ok: true },
        ].map((row) => (
          <div key={row.label} className="flex items-center gap-2.5">
            <span className="w-[128px] shrink-0 text-[10.5px] text-paper/40">{row.label}</span>
            <div className="h-1.5 flex-1 overflow-hidden rounded-full bg-white/8">
              <div
                className={cn("h-full rounded-full", row.ok ? "bg-lime/80" : "bg-white/25")}
                style={{ width: `${row.value}%` }}
              />
            </div>
            <Check
              size={11}
              className={row.ok ? "text-lime" : "text-paper/15"}
            />
          </div>
        ))}
      </div>
      <div className="mt-3 text-[10.5px] leading-relaxed text-paper/42">
        试编码全部在内存完成，达标才落盘
      </div>
    </div>
  );
}

const DEMOS = {
  files: DemoFiles,
  formats: DemoFormats,
  progress: DemoProgress,
  target: DemoTarget,
};

export function GuideView({ onGoConvert }: { onGoConvert: () => void }) {
  const [index, setIndex] = useState(0);
  const [direction, setDirection] = useState(1);
  const page = PAGES[index];
  const Demo = DEMOS[page.demo];

  const go = (next: number) => {
    if (next < 0 || next >= PAGES.length) return;
    setDirection(next > index ? 1 : -1);
    setIndex(next);
  };

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex shrink-0 items-end justify-between gap-4 pb-4">
        <div>
          <h1 className="text-[30px] font-semibold leading-tight tracking-[-0.03em] text-ink">
            使用说明
          </h1>
          <p className="mt-1 text-[12.5px] text-ink/45">
            四个步骤就能跑完一次完整的批量转换
          </p>
        </div>
        <span className="tabular pb-1 text-[11.5px] text-ink/40">
          {index + 1} / {PAGES.length}
        </span>
      </div>

      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1.08fr)_minmax(320px,0.92fr)] gap-4">
        <div className="relative flex min-h-0 flex-col overflow-hidden rounded-card border border-white/70 bg-white/55 p-8 shadow-float">
          <div className="flex min-h-0 flex-1 items-center">
            <motion.div
              key={page.title}
              initial={{ opacity: 0, x: direction * 24 }}
              animate={{ opacity: 1, x: 0 }}
              transition={{ duration: 0.3, ease: [0.22, 1, 0.36, 1] }}
              className="w-full"
            >
                <h2 className="text-[30px] font-semibold leading-tight tracking-[-0.03em] text-ink">
                  {page.title}
                </h2>
                <p className="mt-3 max-w-[460px] text-[13px] leading-6 text-ink/55">
                  {page.lead}
                </p>
                <ul className="mt-7 space-y-3">
                  {page.points.map((point) => (
                    <li key={point} className="flex items-start gap-2.5">
                      <span className="mt-[7px] h-1.5 w-1.5 shrink-0 rounded-full bg-lime-deep" />
                      <span className="text-[12.5px] leading-6 text-ink/62">{point}</span>
                    </li>
                  ))}
                </ul>
                <div className="mt-7 flex items-start gap-2.5 rounded-2xl border border-lime-deep/35 bg-lime/[0.13] px-3.5 py-2.5">
                  <Lightbulb size={14} className="mt-[3px] shrink-0 text-ink/40" />
                  <p className="text-[11.5px] leading-5 text-ink/55">{page.tip}</p>
                </div>
              </motion.div>
          </div>

          <div className="mt-6 flex items-center gap-3">
            <button
              onClick={() => go(index - 1)}
              disabled={index === 0}
              className="grid h-10 w-10 place-items-center rounded-full border border-ink/12 bg-white/70 text-ink/55 transition-colors hover:border-ink/25 hover:text-ink disabled:pointer-events-none disabled:opacity-35"
              aria-label="上一页"
            >
              <ArrowLeft size={16} />
            </button>
            <button
              onClick={() => go(index + 1)}
              disabled={index === PAGES.length - 1}
              className="grid h-10 w-10 place-items-center rounded-full border border-ink/12 bg-white/70 text-ink/55 transition-colors hover:border-ink/25 hover:text-ink disabled:pointer-events-none disabled:opacity-35"
              aria-label="下一页"
            >
              <ArrowRight size={16} />
            </button>

            <div className="ml-2 flex items-center gap-1.5">
              {PAGES.map((item, dotIndex) => (
                <button
                  key={item.title}
                  onClick={() => go(dotIndex)}
                  aria-label={`第 ${dotIndex + 1} 页`}
                  className={cn(
                    "h-1.5 rounded-full transition-[width,background-color] duration-300",
                    dotIndex === index ? "w-6 bg-ink" : "w-1.5 bg-ink/20 hover:bg-ink/35"
                  )}
                />
              ))}
            </div>

            <Button
              variant="lime"
              size="sm"
              className="ml-auto"
              onClick={index === PAGES.length - 1 ? onGoConvert : () => go(index + 1)}
            >
              {index === PAGES.length - 1 ? "开始转换" : "下一步"}
              <ArrowRight size={13} />
            </Button>
          </div>
        </div>

        <div className="relative flex min-h-0 flex-col overflow-hidden rounded-card bg-charcoal p-6 pt-14 text-paper shadow-float">
          <div className="pointer-events-none absolute -right-16 -top-20 h-56 w-56 rounded-full bg-lime/16 blur-[70px]" />
          <div className="absolute left-6 top-5 text-[10.5px] text-paper/48">界面预览</div>
          <span className="absolute right-6 top-6 h-1.5 w-1.5 rounded-full bg-lime/70" />
          <div className="relative flex min-h-0 flex-1 items-center">
            <div className="w-full">
              <motion.div
                key={page.demo}
                initial={{ opacity: 0, y: 10 }}
                animate={{ opacity: 1, y: 0 }}
                transition={{ duration: 0.26, ease: [0.22, 1, 0.36, 1] }}
              >
                <Demo />
                <p className="mt-4 text-[10.5px] leading-5 text-paper/28">{page.caption}</p>
              </motion.div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
