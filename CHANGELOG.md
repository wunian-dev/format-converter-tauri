# 更新日志

本项目所有正式版本的显性变更记录。当前最新版本：**3.0.1**。

## v3.0.1（2026-12-27）

### 新增
- 更换全新 3D 应用图标（窗口、关于页、任务栏、安装包同步更新）

### 修复
- 修复支付宝 / 银行导出的中文账单 CSV（GBK / GB18030）转 XLSX 失败的问题
- 修复部分转换快速失败后，转换按钮一直停在「正在处理…」的问题
- 修复 LibreOffice 路径读取中文 CSV / TSV 时的乱码问题

### 说明
- 本版为 3.0.0 → 3.0.1 更新，可覆盖安装
- 安装包：**FormatConverter-v3.0.1-setup.exe** ｜ 便携版：**FormatConverter-v3.0.1-portable.zip**
- 源码构建所需的 ffprobe.exe 见 v3.0.0 Release 附件

## v3.0.0（2026-12-25）

## 全能格式转换工具 v3.0.0

旧版 PySide6 全面重构为 Tauri 2 + Rust + React，纯本地处理。

### 下载
- **安装版**：`全能格式转换工具_v3.0.0_安装版.exe`（NSIS，86.2 MB）
- **便携版**：`全能格式转换工具_v3.0.0_便携版.zip`（126.6 MB，解压即用，含 ffmpeg / pdfium 引擎）
- **ffprobe.exe**：源码构建所需媒体探测组件（231 MB，放入 `src-tauri/bin/ffmpeg/ffprobe.exe`）

### 功能
- 图片 / 音视频 / PDF / Office / 文本 / 表格转换，约 60+ 格式，4 线程并发
- 按目标大小压缩（图片 / 动图 / 音视频）
- Office：原生 docx/xlsx/csv/tsv 方向 + 安装 LibreOffice 后开启完整互转（doc/xls/ppt/odt/ods/odp/rtf 等）

### 校验
- 非 Office 全矩阵 479/479 通过；Office（LibreOffice）全矩阵 91/91 通过
- `cargo test` 常规单测 11/11 通过

> 完整历史见 [Releases](https://github.com/wunian-dev/format-converter-tauri/releases)。
