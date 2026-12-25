import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type Mode = "convert" | "compress";

export interface FormatOption {
  format: string;
  label: string;
  description: string;
  group: string;
}

export interface FileEntry {
  id: string;
  path: string;
  name: string;
  extension: string;
  category: string;
  categoryLabel: string;
  size: number;
  sizeHuman: string;
  outputs: FormatOption[];
  compressOutputs: FormatOption[];
  note: string | null;
}

export interface EnvStatus {
  ffmpeg: boolean;
  ffprobe: boolean;
  libreoffice: boolean;
  pdfRender: boolean;
  ffmpegVersion: string | null;
}

export interface ProgressPayload {
  jobId: string;
  overall: number;
  fileIndex: number;
  fileTotal: number;
  fileName: string;
  filePercent: number;
  message: string;
}

export interface FailureItem {
  name: string;
  reason: string;
}

export interface FinishedPayload {
  jobId: string;
  mode: Mode;
  total: number;
  success: number;
  failures: FailureItem[];
  outputDir: string;
  elapsedMs: number;
  targetBytes: number;
  produced: string[];
}

export interface Settings {
  lastFormat: string;
  lastDir: string;
  lastFileDir: string;
  lastMode: Mode;
  lastTarget: string;
  lastUnit: string;
}

export interface AppInfo {
  version: string;
  riskStatement: string;
  libreofficeUrl: string;
}

export interface JobRequest {
  files: string[];
  outputDir: string;
  targetFormat: string;
  mode: Mode;
  targetBytes: number;
}

/* ------------------------------------------------------------------
 * 浏览器预览层：非 Tauri 环境（`npm run dev` 直接开浏览器）下用假数据
 * 撑起界面，方便调视觉，不影响打包后的真实调用。
 * ------------------------------------------------------------------ */

export const isNative = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export const PREVIEW_PATHS = [
  "C:\\Users\\Public\\Pictures\\产品主图.png",
  "C:\\Users\\Public\\Pictures\\详情长图.jpg",
  "C:\\Users\\Public\\Pictures\\首页横幅.webp",
  "C:\\Users\\Public\\Pictures\\应用图标.ico",
];

const DESC: Record<string, string> = {
  png: "无损压缩，支持透明通道",
  jpg: "有损压缩，体积小、兼容性最好",
  webp: "现代网页格式，同画质体积更小",
  avif: "新一代高压缩比格式，适合网页",
  tiff: "印刷级无损图像，体积偏大",
  bmp: "无压缩位图，兼容老旧软件",
  ico: "多尺寸应用图标",
  pdf: "按页打包成 PDF 文档",
  mp4: "H.264 + AAC，通用性最好",
  mkv: "封装灵活，适合多音轨",
  gif: "循环动图，最多 256 色",
  mp3: "通用有损音频格式",
  wav: "无损 PCM 音频",
  flac: "无损压缩音频",
};

const opt = (format: string, group: string): FormatOption => ({
  format,
  label: format.toUpperCase(),
  description: DESC[format] ?? "",
  group,
});

const MOCK_OUTPUTS: Record<string, FormatOption[]> = {
  image: ["png", "jpg", "webp", "avif", "tiff", "bmp", "ico", "pdf"].map((f) => opt(f, "image")),
  video: ["mp4", "mkv", "mov", "webm", "gif", "mp3", "wav"].map((f) => opt(f, "media")),
  audio: ["mp3", "wav", "flac", "aac", "m4a", "ogg"].map((f) => opt(f, "media")),
  pdf: ["png", "jpg", "webp", "txt", "html", "docx", "xlsx"].map((f) => opt(f, "document")),
  document: ["pdf", "txt", "md", "html"].map((f) => opt(f, "document")),
  text: ["txt", "md", "html", "json", "csv", "yaml"].map((f) => opt(f, "text")),
  archive: [opt("zip", "archive")],
};

const MOCK_COMPRESS: Record<string, FormatOption[]> = {
  image: ["jpg", "png", "webp", "avif"].map((f) => opt(f, "image")),
  video: ["mp4", "mkv", "webm", "gif"].map((f) => opt(f, "media")),
  audio: ["mp3", "aac", "m4a", "ogg"].map((f) => opt(f, "media")),
  pdf: ["jpg", "png"].map((f) => opt(f, "image")),
};

const MOCK_FILES: Array<[string, string, string, number]> = [
  ["产品主图.png", "png", "image", 2_516_582],
  ["详情长图.jpg", "jpg", "image", 6_461_440],
  ["首页横幅.webp", "webp", "image", 1_258_291],
  ["应用图标.ico", "ico", "image", 131_072],
];

const categoryLabelOf = (category: string) =>
  ({ image: "图片", video: "视频", audio: "音频", pdf: "PDF", document: "文档", text: "文本", archive: "压缩包" })[
    category
  ] ?? "文件";

const mockListeners = {
  progress: new Set<(payload: ProgressPayload) => void>(),
  finished: new Set<(payload: FinishedPayload) => void>(),
};

let mockTimer: number | undefined;

function mockInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const ok = (value: unknown) => Promise.resolve(value as T);
  switch (cmd) {
    case "probe_environment":
      return ok({
        ffmpeg: true,
        ffprobe: true,
        libreoffice: false,
        pdfRender: true,
        ffmpegVersion: "9.0",
      } satisfies EnvStatus);
    case "app_info":
      return ok({
        version: "3.0.0",
        riskStatement:
          "本软件为个人制作，仅供学习交流使用，请勿传播或用于商业用途。使用所产生的一切后果由使用者自行承担。",
        libreofficeUrl: "https://www.libreoffice.org/download/",
      } satisfies AppInfo);
    case "load_settings":
      return ok({
        lastFormat: "",
        lastDir: "C:\\Users\\Public\\Documents\\格式转换",
        lastFileDir: "",
        lastMode: "convert",
        lastTarget: "2.0",
        lastUnit: "MB",
      } satisfies Settings);
    case "save_settings":
      return ok(undefined);
    case "inspect_files": {
      const paths = (args?.paths as string[]) ?? [];
      const entries: FileEntry[] = paths.map((path, index) => {
        const [name, ext, category, size] = MOCK_FILES[index % MOCK_FILES.length];
        return {
          id: `${index}-${ext}`,
          path,
          name,
          extension: ext,
          category,
          categoryLabel: categoryLabelOf(category),
          size,
          sizeHuman: size > 1024 * 1024 ? `${(size / 1024 / 1024).toFixed(1)} MB` : `${Math.round(size / 1024)} KB`,
          outputs: MOCK_OUTPUTS[category] ?? MOCK_OUTPUTS.text,
          compressOutputs: MOCK_COMPRESS[category] ?? [],
          note: null,
        };
      });
      return ok(entries);
    }
    case "start_job": {
      const request = args?.request as JobRequest;
      const id = `preview-${Date.now()}`;
      const files = request.files;
      const total = files.length;
      let fileIndex = 0;
      let percent = 0;
      window.clearInterval(mockTimer);
      mockTimer = window.setInterval(() => {
        percent += 12 + Math.random() * 8;
        if (percent >= 100) {
          percent = 0;
          fileIndex += 1;
        }
        if (fileIndex >= total) {
          window.clearInterval(mockTimer);
          mockListeners.finished.forEach((fn) =>
            fn({
              jobId: id,
              mode: request.mode,
              total,
              success: total,
              failures: [],
              outputDir: request.outputDir || "C:\\Users\\Public\\Documents\\格式转换",
              elapsedMs: 42_600,
              targetBytes: request.targetBytes,
              produced: files.map((file) => file.replace(/\.[^.]+$/, `.${request.targetFormat}`)),
            })
          );
          return;
        }
        mockListeners.progress.forEach((fn) =>
          fn({
            jobId: id,
            overall: ((fileIndex + percent / 100) / total) * 100,
            fileIndex: fileIndex + 1,
            fileTotal: total,
            fileName: files[fileIndex].split(/[\\/]/).pop() ?? "",
            filePercent: percent,
            message: request.mode === "compress" ? "压缩中..." : "转换中...",
          })
        );
      }, 120);
      return ok(id);
    }
    case "cancel_job":
      window.clearInterval(mockTimer);
      return ok(undefined);
    default:
      return ok(undefined);
  }
}

const call = <T,>(cmd: string, args?: Record<string, unknown>) =>
  isNative ? invoke<T>(cmd, args) : mockInvoke<T>(cmd, args);

export const api = {
  probeEnvironment: () => call<EnvStatus>("probe_environment"),
  inspectFiles: (paths: string[]) => call<FileEntry[]>("inspect_files", { paths }),
  startJob: (request: JobRequest) => call<string>("start_job", { request }),
  cancelJob: (jobId: string) => call<void>("cancel_job", { jobId }),
  loadSettings: () => call<Settings>("load_settings"),
  saveSettings: (settings: Settings) => call<void>("save_settings", { settings }),
  openPath: (path: string) => call<void>("open_path", { path }),
  revealPath: (path: string) => call<void>("reveal_path", { path }),
  appInfo: () => call<AppInfo>("app_info"),
  openExternal: (url: string) => call<void>("open_external", { url }),
};

export function onJobProgress(handler: (payload: ProgressPayload) => void): Promise<UnlistenFn> {
  if (!isNative) {
    mockListeners.progress.add(handler);
    return Promise.resolve(() => mockListeners.progress.delete(handler));
  }
  return listen<ProgressPayload>("job:progress", (event) => handler(event.payload));
}

export function onJobFinished(handler: (payload: FinishedPayload) => void): Promise<UnlistenFn> {
  if (!isNative) {
    mockListeners.finished.add(handler);
    return Promise.resolve(() => mockListeners.finished.delete(handler));
  }
  return listen<FinishedPayload>("job:finished", (event) => handler(event.payload));
}
