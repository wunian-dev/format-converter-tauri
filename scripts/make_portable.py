"""组装便携版压缩包并归集安装版到「发布包/」目录。

用法（在项目根目录执行）：
    python scripts/make_portable.py
"""
from __future__ import annotations

import shutil
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RELEASE_DIR = ROOT / "src-tauri" / "target" / "release"
OUT_DIR = ROOT / "发布包"

PORTABLE_DIR_NAME = "全能格式转换工具"
PORTABLE_ZIP_NAME = f"{PORTABLE_DIR_NAME}_v3.0.1_便携版.zip"
README_NAME = "使用说明.txt"

README_TEXT = """全能格式转换工具 v3.0.1（便携版）
=====================================

【使用方法】
1. 将整个文件夹解压到任意位置（不要只单独复制 exe 出来运行）。
2. 双击「全能格式转换工具.exe」即可直接运行，无需安装。

【目录结构说明（请勿删除）】
- 全能格式转换工具.exe      主程序
- bin\\ffmpeg\\ffmpeg.exe    音视频转换 / 动图 / WebP / AVIF 引擎
- bin\\ffmpeg\\ffprobe.exe   媒体信息探测组件
- resources\\pdfium.dll      PDF 渲染与拆图引擎

【Office 转换说明】
- 原生转换（无需安装额外软件）：docx → txt/md/html；xlsx/xlsm → csv；
  csv/tsv → xlsx/csv/txt/json；PDF → png/jpg/txt/html/docx/xlsx。
- 更多 Office 互转（doc/xls/ppt/odt/ods/odp/rtf 等转 pdf/docx/xlsx/图片）：
  需电脑安装 LibreOffice，软件会自动检测 C:\\Program Files\\LibreOffice 或 PATH。
- HEIC/HEIF（iPhone 照片）暂未内置解码器；纯图片扫描 PDF 转文字类需要 OCR 支持。

【运行环境】
Windows 10 / 11 64 位（系统自带 WebView2 运行时）。
"""


def main() -> int:
    if not RELEASE_DIR.is_dir():
        print(f"[错误] 未找到 release 构建目录：{RELEASE_DIR}", file=sys.stderr)
        return 1

    exe = RELEASE_DIR / f"{PORTABLE_DIR_NAME}.exe"
    if not exe.is_file():
        candidates = [
            p for p in RELEASE_DIR.glob("*.exe")
            if not p.name.endswith("-setup.exe")
        ]
        if not candidates:
            print("[错误] release 目录下没有可执行文件，请先完成 tauri build", file=sys.stderr)
            return 1
        exe = candidates[0]

    nsis_dir = RELEASE_DIR / "bundle" / "nsis"
    installers = sorted(nsis_dir.glob("*-setup.exe"), key=lambda p: p.stat().st_mtime, reverse=True) if nsis_dir.is_dir() else []

    ffmpeg_dir = ROOT / "src-tauri" / "bin" / "ffmpeg"
    pdfium_dll = ROOT / "src-tauri" / "resources" / "pdfium.dll"

    OUT_DIR.mkdir(exist_ok=True)
    staging_root = OUT_DIR / "_portable_staging"
    if staging_root.exists():
        shutil.rmtree(staging_root)
    package_root = staging_root / PORTABLE_DIR_NAME

    print(f"[便携版] 使用主程序：{exe}")
    (package_root / "bin" / "ffmpeg").mkdir(parents=True)
    (package_root / "resources").mkdir(parents=True)

    shutil.copy2(exe, package_root / exe.name)
    # 便携目录里的 exe 统一命名规范
    target_exe = package_root / f"{PORTABLE_DIR_NAME}.exe"
    if exe.name != target_exe.name:
        (package_root / exe.name).rename(target_exe)

    shutil.copy2(ffmpeg_dir / "ffmpeg.exe", package_root / "bin" / "ffmpeg" / "ffmpeg.exe")
    shutil.copy2(ffmpeg_dir / "ffprobe.exe", package_root / "bin" / "ffmpeg" / "ffprobe.exe")
    shutil.copy2(pdfium_dll, package_root / "resources" / "pdfium.dll")
    (package_root / README_NAME).write_text(README_TEXT, encoding="utf-8-sig")

    zip_path = OUT_DIR / PORTABLE_ZIP_NAME
    if zip_path.exists():
        zip_path.unlink()

    print(f"[便携版] 正在压缩 -> {zip_path.name} ...")
    with zipfile.ZipFile(zip_path, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=6, allowZip64=True) as zf:
        for file in sorted(package_root.rglob("*")):
            if file.is_file():
                arcname = str(Path(PORTABLE_DIR_NAME) / file.relative_to(package_root)).replace("\\", "/")
                zf.write(file, arcname=arcname)

    shutil.rmtree(staging_root)
    size_mb = zip_path.stat().st_size / (1024 * 1024)
    print(f"[便携版] 完成：{zip_path}（{size_mb:.1f} MB）")

    if installers:
        installer_src = installers[0]
        installer_dst = OUT_DIR / f"{PORTABLE_DIR_NAME}_v3.0.1_安装版.exe"
        shutil.copy2(installer_src, installer_dst)
        print(f"[安装版] 已归集：{installer_dst}（{installer_dst.stat().st_size / (1024 * 1024):.1f} MB）")
    else:
        print("[提示] 未找到 NSIS 安装包（如只需便携版可忽略）")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
