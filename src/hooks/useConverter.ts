import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  api,
  isNative,
  onJobFinished,
  onJobProgress,
  PREVIEW_PATHS,
  type AppInfo,
  type EnvStatus,
  type FileEntry,
  type FinishedPayload,
  type FormatOption,
  type Mode,
  type ProgressPayload,
  type Settings,
} from "@/lib/api";
import { parseSizeToBytes } from "@/lib/utils";

const DEFAULT_SETTINGS: Settings = {
  lastFormat: "",
  lastDir: "",
  lastFileDir: "",
  lastMode: "convert",
  lastTarget: "2.0",
  lastUnit: "MB",
};

export type Converter = ReturnType<typeof useConverter>;

export function useConverter() {
  const [entries, setEntries] = useState<FileEntry[]>([]);
  const [mode, setMode] = useState<Mode>("convert");
  const [format, setFormat] = useState("");
  const [targetValue, setTargetValue] = useState("2.0");
  const [targetUnit, setTargetUnit] = useState("MB");
  const [outputDir, setOutputDir] = useState("");
  const [env, setEnv] = useState<EnvStatus | null>(null);
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [loadingPaths, setLoadingPaths] = useState(false);
  const [starting, setStarting] = useState(false);
  const [jobId, setJobId] = useState<string | null>(null);
  const [progress, setProgress] = useState<ProgressPayload | null>(null);
  const [result, setResult] = useState<FinishedPayload | null>(null);
  const [error, setError] = useState<string | null>(null);

  const settingsRef = useRef<Settings>(DEFAULT_SETTINGS);
  const hydratedRef = useRef(false);
  // 快速失败的任务可能在 start_job 的 invoke 返回之前就发出 job:finished，
  // 用已结束集合拦截迟到的 setJobId，避免按钮永久卡在「正在处理…」
  const finishedIdsRef = useRef<Set<string>>(new Set());
  const listenersReadyRef = useRef<Promise<void>>(Promise.resolve());

  useEffect(() => {
    let alive = true;
    (async () => {
      try {
        const [environment, appInfo, settings] = await Promise.all([
          api.probeEnvironment(),
          api.appInfo(),
          api.loadSettings(),
        ]);
        if (!alive) return;
        setEnv(environment);
        setInfo(appInfo);
        settingsRef.current = { ...settings };
        if (settings.lastTarget) setTargetValue(settings.lastTarget);
        if (settings.lastUnit) setTargetUnit(settings.lastUnit);
        if (settings.lastDir) setOutputDir(settings.lastDir);
        if (settings.lastFormat) setFormat(settings.lastFormat);
        hydratedRef.current = true;
        // 浏览器里跑 npm run dev 时，?demo=files 可直接看满队列的样子
        if (!isNative && new URLSearchParams(window.location.search).has("demo")) {
          const seeded = await api.inspectFiles(PREVIEW_PATHS);
          if (alive) setEntries(seeded);
        }
        if (!isNative && new URLSearchParams(window.location.search).get("mode") === "compress") {
          setMode("compress");
        }
      } catch (cause) {
        if (alive) setError(String(cause));
      }
    })();
    return () => {
      alive = false;
    };
  }, []);

  useEffect(() => {
    const disposers: Array<() => void> = [];
    const progressReady = onJobProgress((payload) => {
      setProgress(payload);
    }).then((un) => disposers.push(un));
    const finishedReady = onJobFinished((payload) => {
      const finished = finishedIdsRef.current;
      finished.add(payload.jobId);
      if (finished.size > 32) {
        finished.delete(finished.values().next().value as string);
      }
      setResult(payload);
      setProgress(null);
      setJobId(null);
    }).then((un) => disposers.push(un));
    listenersReadyRef.current = Promise.all([progressReady, finishedReady]).then(() => undefined);
    return () => {
      disposers.forEach((dispose) => dispose());
    };
  }, []);

  // 后端已经校验过路径，这里只做去重合并
  const addPaths = useCallback(async (paths: string[]) => {
    if (!paths.length) return;
    setLoadingPaths(true);
    setError(null);
    try {
      const fresh = await api.inspectFiles(paths);
      setEntries((prev) => {
        const seen = new Set(prev.map((entry) => entry.path.toLowerCase()));
        const merged = [...prev];
        for (const entry of fresh) {
          if (!seen.has(entry.path.toLowerCase())) {
            merged.push(entry);
            seen.add(entry.path.toLowerCase());
          }
        }
        return merged;
      });
      setResult(null);
    } catch (cause) {
      setError(String(cause));
    } finally {
      setLoadingPaths(false);
    }
  }, []);

  const removePaths = useCallback((paths: string[]) => {
    const target = new Set(paths.map((p) => p.toLowerCase()));
    setEntries((prev) => prev.filter((entry) => !target.has(entry.path.toLowerCase())));
    setResult(null);
  }, []);

  const clear = useCallback(() => {
    setEntries([]);
    setResult(null);
    setProgress(null);
    setError(null);
  }, []);

  const formats = useMemo<FormatOption[]>(() => {
    if (!entries.length) return [];
    const key = mode === "convert" ? "outputs" : "compressOutputs";
    const [first, ...rest] = entries;
    let merged: FormatOption[] = [...first[key]];
    for (const entry of rest) {
      const allowed = new Set(entry[key].map((option) => option.format));
      merged = merged.filter((option) => allowed.has(option.format));
    }
    return merged.sort((a, b) => a.format.localeCompare(b.format));
  }, [entries, mode]);

  // 目标格式必须始终落在「所有文件都支持」的交集里
  useEffect(() => {
    if (!formats.length) {
      if (format) setFormat("");
      return;
    }
    if (!formats.some((option) => option.format === format)) {
      setFormat(formats[0].format);
    }
  }, [formats, format]);

  const targetBytes = useMemo(
    () => parseSizeToBytes(targetValue, targetUnit),
    [targetValue, targetUnit]
  );

  const totalSize = useMemo(
    () => entries.reduce((sum, entry) => sum + entry.size, 0),
    [entries]
  );

  // 设置持久化（节流，避免频繁写盘）
  useEffect(() => {
    if (!hydratedRef.current) return;
    const timer = window.setTimeout(() => {
      const next: Settings = {
        lastFormat: format,
        lastDir: outputDir,
        lastFileDir: entries.length ? entries[0].path.replace(/[\\/][^\\/]+$/, "") : settingsRef.current.lastFileDir,
        lastMode: mode,
        lastTarget: targetValue,
        lastUnit: targetUnit,
      };
      settingsRef.current = next;
      api.saveSettings(next).catch(() => undefined);
    }, 500);
    return () => window.clearTimeout(timer);
  }, [format, outputDir, mode, targetValue, targetUnit, entries]);

  const start = useCallback(async () => {
    if (!entries.length || !format || starting || jobId) return;
    if (mode === "compress" && targetBytes <= 0) {
      setError("请输入大于 0 的目标大小");
      return;
    }
    setStarting(true);
    setError(null);
    setResult(null);
    setProgress({
      jobId: "pending",
      overall: 0,
      fileIndex: 0,
      fileTotal: entries.length,
      fileName: entries[0]?.name ?? "",
      filePercent: 0,
      message: "准备中...",
    });
    try {
      // 保证事件监听先于任务启动，避免极快失败的任务丢失 job:finished
      await listenersReadyRef.current;
      const id = await api.startJob({
        files: entries.map((entry) => entry.path),
        outputDir,
        targetFormat: format,
        mode,
        targetBytes: mode === "compress" ? targetBytes : 0,
      });
      if (!finishedIdsRef.current.has(id)) {
        setJobId(id);
      }
    } catch (cause) {
      setProgress(null);
      setError(String(cause));
    } finally {
      setStarting(false);
    }
  }, [entries, format, mode, targetBytes, outputDir, starting, jobId]);

  const cancel = useCallback(async () => {
    if (!jobId) return;
    try {
      await api.cancelJob(jobId);
    } catch {
      // 取消失败时保持当前状态，等待后端结束事件
    }
  }, [jobId]);

  // 浏览器预览：?demo=1&auto=1 自动跑一次任务，方便看进度/结果面板
  const autoStartedRef = useRef(false);
  useEffect(() => {
    if (isNative || autoStartedRef.current) return;
    if (!new URLSearchParams(window.location.search).has("auto")) return;
    if (!entries.length || !format) return;
    autoStartedRef.current = true;
    void start();
  }, [entries, format, start]);

  return {
    entries,
    mode,
    format,
    targetValue,
    targetUnit,
    outputDir,
    env,
    info,
    loadingPaths,
    progress,
    result,
    error,
    formats,
    targetBytes,
    totalSize,
    running: starting || Boolean(jobId),
    setMode,
    setFormat,
    setTargetValue,
    setTargetUnit,
    setOutputDir,
    setError,
    addPaths,
    removePaths,
    clear,
    start,
    cancel,
  };
}
