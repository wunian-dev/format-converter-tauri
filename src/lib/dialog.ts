import { open } from "@tauri-apps/plugin-dialog";
import { PREVIEW_PATHS, isNative } from "@/lib/api";

export async function pickFiles(defaultPath?: string): Promise<string[]> {
  if (!isNative) return [...PREVIEW_PATHS];
  const result = await open({
    multiple: true,
    directory: false,
    title: "选择要转换的文件",
    defaultPath: defaultPath || undefined,
  });
  if (!result) return [];
  return Array.isArray(result) ? result : [result];
}

export async function pickDirectory(defaultPath?: string): Promise<string | null> {
  if (!isNative) return "C:\\Users\\Public\\Documents\\格式转换";
  const result = await open({
    directory: true,
    multiple: false,
    title: "选择输出目录",
    defaultPath: defaultPath || undefined,
  });
  if (!result || Array.isArray(result)) return null;
  return result;
}
