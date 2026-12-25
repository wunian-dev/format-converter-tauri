import { type AppInfo } from "@/lib/api";

export function StatusBar({ info }: { info: AppInfo | null }) {
  return (
    <footer className="flex h-9 shrink-0 items-center gap-2.5 px-5 text-[11px] text-ink/42">
      <span className="tabular">V{info?.version ?? "3.0.0"}</span>
      <span className="text-ink/20">·</span>
      <span>制作者：五年（hhqwx001）</span>
      <span className="text-ink/20">·</span>
      <span>本地处理，不上传任何文件</span>

      <span
        className="ml-auto max-w-[52%] truncate text-ink/48"
        title={info?.riskStatement}
      >
        {info?.riskStatement}
      </span>
    </footer>
  );
}
