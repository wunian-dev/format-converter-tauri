import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/components/ui/dialog";
import { Button } from "@/components/ui/button";
import { api, type AppInfo } from "@/lib/api";

export function AboutDialog({
  open,
  onOpenChange,
  info,
}: {
  open: boolean;
  onOpenChange: (next: boolean) => void;
  info: AppInfo | null;
}) {
  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent>
        <div className="flex items-center gap-3">
          <img
            src="/icon.png"
            alt="应用图标"
            draggable={false}
            className="h-10 w-10 select-none rounded-[14px] object-contain"
          />
          <div>
            <DialogTitle>全能格式转换工具</DialogTitle>
            <DialogDescription className="mt-1">
              V{info?.version ?? "3.0.0"} · Tauri + Rust 重构版 · 制作者：五年（hhqwx001）
            </DialogDescription>
          </div>
        </div>

        <div className="mt-6 grid grid-cols-3 gap-2">
          {[
            { label: "本地处理", value: "不上传" },
            { label: "图片 / 音视频", value: "FFmpeg" },
            { label: "PDF 引擎", value: "pdfium" },
          ].map((item) => (
            <div key={item.label} className="rounded-2xl bg-ink/[0.045] px-3 py-2.5">
              <div className="text-[13px] font-semibold text-ink">{item.value}</div>
              <div className="mt-0.5 text-[10.5px] text-ink/40">{item.label}</div>
            </div>
          ))}
        </div>

        <p className="mt-5 rounded-2xl bg-[#F0EEE8] px-3.5 py-2.5 text-[11px] leading-[1.7] text-ink/45">
          {info?.riskStatement}
        </p>

        <div className="mt-5 flex items-center justify-end gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => info && api.openExternal(info.libreofficeUrl)}
          >
            LibreOffice 下载
          </Button>
          <Button variant="lime" size="sm" onClick={() => onOpenChange(false)}>
            知道了
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
