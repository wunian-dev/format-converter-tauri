import { useEffect, useState } from "react";
import { AlertCircle, Plus, X } from "lucide-react";
import { Button } from "@/components/ui/button";
import { DropZone } from "@/components/DropZone";
import { FileQueue } from "@/components/FileQueue";
import { EngineNote } from "@/components/EngineNote";
import { ProgressPanel } from "@/components/ProgressPanel";
import { ResultPanel } from "@/components/ResultPanel";
import { SettingsPanel } from "@/components/SettingsPanel";
import { pickDirectory, pickFiles } from "@/lib/dialog";
import { humanSize } from "@/lib/utils";
import { api } from "@/lib/api";
import type { Converter } from "@/hooks/useConverter";

export function ConvertView({
  converter,
  dragging,
}: {
  converter: Converter;
  dragging: boolean;
}) {
  const [selected, setSelected] = useState<Set<string>>(new Set());
  const {
    entries,
    mode,
    format,
    formats,
    targetValue,
    targetUnit,
    targetBytes,
    outputDir,
    progress,
    result,
    error,
    loadingPaths,
    running,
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
  } = converter;

  useEffect(() => {
    const alive = new Set(entries.map((entry) => entry.path));
    setSelected((prev) => new Set([...prev].filter((path) => alive.has(path))));
  }, [entries]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key !== "Delete" || selected.size === 0) return;
      removePaths([...selected]);
      setSelected(new Set());
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [selected, removePaths]);

  const handlePick = async () => {
    const files = await pickFiles(outputDir || undefined);
    if (files.length) await addPaths(files);
  };

  const handlePickDir = async () => {
    const directory = await pickDirectory(outputDir || undefined);
    if (directory) setOutputDir(directory);
  };

  const totalLabel = humanSize(entries.reduce((sum, entry) => sum + entry.size, 0));
  const { env } = converter;

  const leftPane = result ? (
    <ResultPanel
      key="result"
      result={result}
      onOpenDir={() => api.openPath(result.outputDir || outputDir)}
      onReset={() => {
        clear();
        setSelected(new Set());
      }}
      onReveal={(path) => api.revealPath(path)}
    />
  ) : progress ? (
    <ProgressPanel
      key="progress"
      progress={progress}
      entries={entries}
      mode={mode}
      onCancel={cancel}
    />
  ) : entries.length > 0 ? (
    <FileQueue
      key="queue"
      entries={entries}
      format={format}
      mode={mode}
      selected={selected}
      totalSize={totalLabel}
      onToggle={(path) =>
        setSelected((prev) => {
          const next = new Set(prev);
          if (next.has(path)) next.delete(path);
          else next.add(path);
          return next;
        })
      }
      onRemove={(path) => removePaths([path])}
      onRemoveSelected={() => {
        removePaths([...selected]);
        setSelected(new Set());
      }}
      onClear={() => {
        clear();
        setSelected(new Set());
      }}
      onReveal={(path) => api.revealPath(path)}
      onAdd={handlePick}
    />
  ) : (
    <DropZone key="drop" dragging={dragging} loading={loadingPaths} onPick={handlePick} />
  );

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex shrink-0 items-end justify-between gap-4 pb-4">
        <div>
          <h1 className="text-[30px] font-semibold leading-tight tracking-[-0.03em] text-ink">
            转换工作台
          </h1>
          <p className="mt-1 text-[12.5px] text-ink/55">
            拖入文件 → 选择目标格式 → 一次批量完成，全程在本地处理
          </p>
        </div>
        <div className="flex items-center gap-2.5 pb-1">
          {entries.length > 0 && (
            <span className="tabular text-[11.5px] text-ink/50">
              共 {entries.length} 个文件 · {totalLabel}
            </span>
          )}
          <Button variant="outline" size="sm" onClick={handlePick}>
            <Plus size={13} strokeWidth={2.4} />
            添加文件
          </Button>
        </div>
      </div>

      {error && (
        <div className="mb-3 flex shrink-0 items-start gap-2 rounded-2xl border border-[#E9C4BE] bg-[#FBE9E6] px-3.5 py-2.5 text-[12px] leading-5 text-[#8F3B33]">
            <AlertCircle size={14} className="mt-0.5 shrink-0" />
            <span className="min-w-0 flex-1 break-words">{error}</span>
            <button
              onClick={() => setError(null)}
              className="grid h-5 w-5 shrink-0 place-items-center rounded-full transition-colors hover:bg-[#8F3B33]/10"
              aria-label="关闭提示"
            >
              <X size={12} />
            </button>
          </div>
        )}

      <div className="grid min-h-0 flex-1 grid-cols-[minmax(0,1.5fr)_minmax(336px,0.94fr)] gap-4 pb-1">
        <div className="min-h-0">
          {leftPane}
        </div>
        <div className="flex min-h-0 flex-col gap-4 overflow-y-auto pb-1">
          <div className={mode === "compress" ? "min-h-0 flex-1" : "shrink-0"}>
            <SettingsPanel
              mode={mode}
              onModeChange={setMode}
              formats={formats}
              format={format}
              onFormatChange={setFormat}
              targetValue={targetValue}
              targetUnit={targetUnit}
              targetBytes={targetBytes}
              onTargetValueChange={setTargetValue}
              onTargetUnitChange={setTargetUnit}
              outputDir={outputDir}
              onPickDir={handlePickDir}
              onOpenDir={() => api.openPath(outputDir)}
              count={entries.length}
              onStart={start}
              running={running}
            />
          </div>
          {mode === "convert" && (
            <div className="min-h-0 flex-1">
              <EngineNote
                ffmpegVersion={env?.ffmpegVersion}
                libreoffice={Boolean(env?.libreoffice)}
              />
            </div>
          )}
        </div>
      </div>
    </div>
  );
}
