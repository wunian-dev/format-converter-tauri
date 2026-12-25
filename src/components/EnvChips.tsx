import { Tooltip } from "@/components/ui/tooltip";
import { cn } from "@/lib/utils";
import type { EnvStatus } from "@/lib/api";

type Item = {
  key: string;
  label: string;
  ok: boolean;
  hint: string;
};

export function EnvChips({ env }: { env: EnvStatus | null }) {
  const items: Item[] = [
    {
      key: "ffmpeg",
      label: "FFmpeg",
      ok: Boolean(env?.ffmpeg && env?.ffprobe),
      hint: env?.ffmpeg
        ? `音视频转换、WebP / AVIF 编码已就绪${env.ffmpegVersion ? `（${env.ffmpegVersion}）` : ""}`
        : "未找到 ffmpeg：音视频转换不可用。把 ffmpeg.exe / ffprobe.exe 放到程序目录 bin\\ffmpeg 即可",
    },
    {
      key: "pdf",
      label: "PDF 引擎",
      ok: Boolean(env?.pdfRender),
      hint: env?.pdfRender
        ? "pdfium 已加载：PDF 渲染、文本提取、转 Word / Excel 可用"
        : "缺少 pdfium.dll：PDF 相关能力不可用",
    },
    {
      key: "libreoffice",
      label: "LibreOffice",
      ok: Boolean(env?.libreoffice),
      hint: env?.libreoffice
        ? "已检测到 LibreOffice：Word / Excel / PPT / WPS 互转可用"
        : "未安装 LibreOffice：Office 文档互转不可用（txt / md / csv 等方向仍可原生完成）",
    },
  ];

  return (
    <div className="flex items-center gap-1.5">
      {items.map((item) => (
        <Tooltip key={item.key} label={item.hint}>
          <div
            className={cn(
              "flex h-7 cursor-default items-center gap-1.5 rounded-full border px-2.5 text-[11.5px] transition-colors",
              item.ok
                ? "border-ink/10 bg-white/60 text-ink/65"
                : "border-[#E2B25A]/40 bg-[#F7EEDC]/80 text-[#8A6420]"
            )}
          >
            <span
              className={cn(
                "h-1.5 w-1.5 rounded-full",
                item.ok ? "bg-lime-deep" : "bg-[#D9A03C]"
              )}
            />
            {item.label}
          </div>
        </Tooltip>
      ))}
    </div>
  );
}
