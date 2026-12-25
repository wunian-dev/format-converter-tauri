import { Check, Cpu } from "lucide-react";

const ROWS = [
  { title: "文件不出本机", detail: "全程离线处理" },
  { title: "源文件只读", detail: "重名自动加序号" },
  { title: "失败可追溯", detail: "单独给出原因" },
];

export function EngineNote({
  ffmpegVersion,
  libreoffice,
}: {
  ffmpegVersion?: string | null;
  libreoffice: boolean;
}) {
  return (
    <div className="relative flex h-full min-h-[140px] flex-col overflow-hidden rounded-card bg-charcoal p-4 text-paper shadow-float">
      <div className="pointer-events-none absolute -right-10 -top-14 h-40 w-40 rounded-full bg-lime/12 blur-[60px]" />

      <div className="flex items-center gap-2">
        <span className="grid h-5 w-5 place-items-center rounded-full bg-lime text-ink">
          <Cpu size={11} strokeWidth={2.4} />
        </span>
        <span className="text-[11px] text-paper/55">本地处理引擎</span>
      </div>

      <div className="mt-2.5 space-y-1.5">
        {ROWS.map((row) => (
          <div
            key={row.title}
            className="flex items-center gap-1.5 whitespace-nowrap text-[11px] leading-4"
          >
            <Check size={10} className="shrink-0 text-lime/80" strokeWidth={3} />
            <span className="text-paper/78">{row.title}</span>
            <span className="text-paper/20">·</span>
            <span className="text-[10.5px] text-paper/45">{row.detail}</span>
          </div>
        ))}
      </div>

      <div className="mt-auto truncate pt-2 text-[9.5px] text-paper/25">
        FFmpeg {ffmpegVersion || "—"} · pdfium · LibreOffice {libreoffice ? "已就绪" : "未安装"}
      </div>
    </div>
  );
}
