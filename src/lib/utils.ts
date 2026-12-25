import { clsx, type ClassValue } from "clsx";
import { twMerge } from "tailwind-merge";

export function cn(...inputs: ClassValue[]) {
  return twMerge(clsx(inputs));
}

const UNITS: Record<string, number> = {
  B: 1,
  KB: 1024,
  MB: 1024 * 1024,
  GB: 1024 * 1024 * 1024,
};

export function parseSizeToBytes(value: string, unit: string): number {
  const numeric = Number.parseFloat(value.trim());
  if (!Number.isFinite(numeric) || numeric <= 0) return 0;
  const factor = UNITS[unit.trim().toUpperCase()] ?? UNITS.MB;
  return Math.round(numeric * factor);
}

export function humanSize(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  let value = bytes;
  for (const unit of ["B", "KB", "MB", "GB"]) {
    if (value < 1024) {
      return `${value < 10 ? value.toFixed(1) : Math.round(value)} ${unit}`;
    }
    value /= 1024;
  }
  return `${value.toFixed(1)} TB`;
}

export function formatDuration(ms: number): string {
  if (ms < 1000) return `${Math.max(1, Math.round(ms))} ms`;
  const seconds = ms / 1000;
  if (seconds < 60) return `${seconds.toFixed(1)} s`;
  const minutes = Math.floor(seconds / 60);
  const rest = Math.round(seconds % 60);
  return `${minutes} 分 ${rest} 秒`;
}

export const CATEGORY_GLYPH: Record<string, string> = {
  image: "IMG",
  video: "VID",
  audio: "AUD",
  pdf: "PDF",
  text: "TXT",
  document: "DOC",
  spreadsheet: "XLS",
  presentation: "PPT",
  archive: "ZIP",
  other: "FILE",
};

export function categoryGlyph(category: string): string {
  return CATEGORY_GLYPH[category] ?? "FILE";
}

export function formatGroupLabel(group: string): string {
  return (
    {
      图片: "图片",
      文本: "文本",
      PDF: "PDF",
      文档: "Office 文档",
      音视频: "音视频",
      压缩包: "压缩包",
    }[group] ?? group
  );
}
