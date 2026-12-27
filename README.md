# 全能格式转换工具 · Tauri 重构版

[![Release](https://img.shields.io/github/v/release/wunian-dev/format-converter-tauri?style=flat-square&color=7c6bd9)](https://github.com/wunian-dev/format-converter-tauri/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/wunian-dev/format-converter-tauri/total?style=flat-square&color=7c6bd9)](https://github.com/wunian-dev/format-converter-tauri/releases)
[![License](https://img.shields.io/github/license/wunian-dev/format-converter-tauri?style=flat-square&color=7c6bd9)](LICENSE)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%2F%2011-7c6bd9?style=flat-square)](#直接使用预编译版本推荐普通用户)

<p align="center"><img src=".github/splash.png" alt="全能格式转换工具" /></p>

旧版「全能格式转换工具 v2.0」（PySide6，V2.2.5，作者：五年 / hhqwx001）的全面重构项目：
前端升级为 React + Tailwind 组件，后端由 Python 迁移到 Rust，通过 Tauri Commands 暴露本地能力。
支持图片、音视频、PDF、Office 文档、文本与表格的格式转换与按目标大小压缩，约 60+ 格式，纯本地处理、文件不上传。

当前版本号：**3.0.1**

> 📦 **下载**：[GitHub Releases v3.0.1](https://github.com/wunian-dev/format-converter-tauri/releases/tag/v3.0.1)
> 提供 `FormatConverter-v3.0.1-setup.exe`（NSIS 安装包）、`FormatConverter-v3.0.1-portable.zip`
> （便携版，解压即用，内置 ffmpeg / pdfium 引擎）与 `ffprobe.exe`（源码构建用）。

## 界面预览

| 转换工作台 | 转换进行中 |
| --- | --- |
| ![转换工作台](docs/screenshots/01-workbench.png) | ![转换进行中](docs/screenshots/02-converting.png) |
| **转换完成** | **按目标大小压缩** |
| ![转换完成](docs/screenshots/03-result.png) | ![按目标大小压缩](docs/screenshots/04-compress.png) |

---

## 当前状态

| 部分 | 状态 | 说明 |
| --- | --- | --- |
| 前端界面 | ✅ 已完成 | 转换工作台 / 使用说明 / 关于弹窗 / 空态 / 队列 / 进度 / 结果 / 压缩全部页面 |
| 前端构建 | ✅ 通过 | `npm run build`（tsc + vite）无错误 |
| 界面预览 | ✅ 实机截图 | 1200×830 实机窗口 4 张，见 `docs/screenshots/` |
| Rust 内核代码 | ✅ 已编译 | 11 个模块 + `engine/mod.rs` 统一分派，`cargo check` 无警告 |
| 命令层接线 | ✅ 已完成 | `job.rs`（线程 / 取消 / 事件）+ `commands.rs`（10 个命令）+ `lib.rs` 注册 |
| 单元与回归测试 | ✅ 通过 | 常规单测 13/13；非 Office 全矩阵 479/479；LibreOffice Office 全矩阵 107/107（4 线程并发实测，含 GB18030 中文账单 CSV） |
| 实机启动 | ✅ 冒烟通过 | debug 二进制可启动，命令注册正常，无 panic |
| 打包 | ✅ 双产物 | `一键打包.bat` 同时生成 NSIS 安装版与便携版 zip，统一归集到 `发布包/` 并发布到 Releases |

> **界面与真实转换现在可以完整跑通**：`一键启动.bat` 进入开发模式即可直接使用。

---

## 技术栈

- **壳**：Tauri 2（无边框窗口 1200×830，最小 1040×720）
- **前端**：React 18 + TypeScript 5.7 + Vite 5 + Tailwind 3.4 + framer-motion 11
- **组件**：Radix UI 原语（dialog / select / progress / tooltip / scroll-area）+ lucide-react 图标 + 自建 shadcn 风格 Button
- **后端**：Rust（image、resvg、pdfium-render、zip、flate2、chardetng、encoding_rs）
- **本地依赖**：FFmpeg / FFprobe（随包）、pdfium.dll（随包）、LibreOffice（可选，Office 互转用）

---

## 目录结构

```
全能格式转换工具-Tauri/
├─ src/                     前端
│  ├─ components/           业务组件 + ui 原语
│  ├─ views/                ConvertView / GuideView
│  ├─ hooks/useConverter.ts 状态机（文件、模式、格式、进度、结果、设置持久化）
│  └─ lib/                  api（Tauri 调用）、utils、dialog
├─ src-tauri/               后端
│  ├─ src/model.rs          前后端 DTO（camelCase）
│  ├─ src/engine/           转换与压缩内核（11 个模块）
│  ├─ bin/ffmpeg/           ffmpeg.exe / ffprobe.exe（硬链接，勿删旧项目）
│  ├─ resources/pdfium.dll  PDF 渲染引擎
│  └─ tauri.conf.json       窗口、打包资源、CSP
├─ docs/                    审查报告、使用说明、screenshots/ 实机截图
├─ scripts/make_portable.py  组装便携版 zip 并归集安装版到「发布包/」
├─ 一键启动.bat              开发模式启动
└─ 一键打包.bat              一键生成安装版 + 便携版（输出至「发布包/」）
```

---

## 快速开始

### 直接使用预编译版本（推荐普通用户）

- 安装版：从 [Releases](https://github.com/wunian-dev/format-converter-tauri/releases/tag/v3.0.1) 下载 `FormatConverter-v3.0.1-setup.exe`，按向导安装；
- 便携版：下载 `FormatConverter-v3.0.1-portable.zip`，整文件夹解压后双击 `全能格式转换工具.exe`。
  （便携版请勿只把 exe 单独拷出来，需保留同目录的 `bin/ffmpeg` 与 `resources/pdfium.dll`。）

> 仓库源码不直接存放超过 GitHub 单文件 100MB 限制的二进制：
> `ffprobe.exe`、安装版与便携版 zip 均以 Release 附件形式分发；仓库内保留的 `ffmpeg.exe`（83.6MB）
> 超过 50MB 建议值但可正常克隆。从源码自行构建前，请从 Release 附件或旧版安装目录补齐
> `src-tauri/bin/ffmpeg/ffprobe.exe`。

系统要求：Windows 10 / 11 64 位（依赖系统自带的 WebView2 运行时）。

### 从源码运行（需要 Node.js 18+ 与 Rust 工具链）

```bat
一键启动.bat
```
等价于 `npm install && npm run tauri dev`。三个 `.bat` 脚本会自动探测 `%LOCALAPPDATA%\Programs\nodejs` 下的便携版 Node。

### 界面预览（不需要 Rust）

```bat
预览界面.bat
```

启动 Vite 并打开 `http://localhost:5273/`，用假数据看全部界面与动效。支持调试参数：
`?demo=1` 预置文件、`?demo=1&auto=1` 自动跑一遍转换、`?mode=compress` 压缩模式、`?tab=guide` 使用说明。

### 打包

```bat
一键打包.bat
```
或 `npm run tauri build`（生成 NSIS 安装包后由 `scripts/make_portable.py` 组装便携版，产物统一进入 `发布包/`）。

### 测试

```bash
cd src-tauri
cargo test                                    # 常规单元测试
cargo test exhaustive_matrix -- --ignored --nocapture      # 全格式转换/压缩矩阵（4 线程并发实测）
cargo test office_libreoffice_matrix -- --ignored --nocapture  # Office 全矩阵（需安装 LibreOffice）
```

---

## 本地依赖说明

| 依赖 | 位置 | 备注 |
| --- | --- | --- |
| Node.js | `%LOCALAPPDATA%\Programs\nodejs` | 可选，未在 PATH 时脚本自动识别便携目录 |
| ffmpeg | `src-tauri/bin/ffmpeg/` | 随仓库分发（静态构建，无需附带 DLL） |
| ffprobe | `src-tauri/bin/ffmpeg/` | 超 GitHub 单文件限制，从 Releases 附件获取后放入该目录 |
| pdfium.dll | `src-tauri/resources/` | 7.8 MB，随包分发 |
| LibreOffice | 系统安装（可选） | 未安装时原生 Office 方向仍可用；安装后开启完整 Office 互转 |

---

## 与旧版的差异（摘要）

- 去掉了无边框自绘标题栏的重复实现，改为 Tauri 原生无边框 + 前端拖拽区
- 转换逻辑从 Python 线程 + 子进程迁到 Rust 线程 + 受控子进程（CREATE_NO_WINDOW、可取消、超时保护）
- 设置持久化从 `settings.json` 迁到 Tauri 应用配置目录
- 新增：环境自检胶囊、文件队列状态可视化、逐文件进度、失败明细、目标大小实时换算
- 保留：格式转换 / 按目标大小压缩两条主线，以及旧版的全部格式矩阵与压缩逼近算法

详细审查与迁移对照见 [`docs/审查与改造说明.md`](docs/审查与改造说明.md)。

---

## 已知限制

1. 混合类型文件没有共同目标格式时，界面会提示分批处理（与旧版交集逻辑一致）。
2. 安装 LibreOffice 后可启用完整 Office 互转（doc/xls/ppt/odt/ods/odp/rtf 等转 pdf/docx/xlsx/图片）；未安装时原生方向（docx→txt/md/html、xlsx→csv、csv/tsv→xlsx 等）仍可用。
3. 动图 GIF 按目标大小压缩：目标为 WebP 时保留帧动画；目标为 JPG/PNG/AVIF 时输出首帧静态图。
4. HEIC / HEIF（iPhone 照片）暂未内置解码器，不作为支持输入展示；纯图片型扫描 PDF 无文字层，转 docx/xlsx 会明确提示「可能是扫描件」（未内置 OCR）。
5. 国产 WPS 私有格式（.wps/.wpt/.et/.ett/.dps/.dpt）与 .wpd 不在支持输入列表内。

---


## 常见问题（FAQ）

**Q：文件会上传到服务器吗？**

A：不会。所有转换与压缩均在本机完成，无账号、不联网、不上传任何用户文件。

**Q：为什么部分 Office 格式提示需要 LibreOffice？**

A：docx / xlsx / xlsm / csv / tsv / PDF 等常用方向为原生实现；doc / xls / ppt / odt / ods / odp / rtf 互转依赖本机安装的 LibreOffice，安装后程序会自动检测并启用。

**Q：中文账单 CSV 转 Excel 失败或乱码怎么办？**

A：v3.0.1 起统一自动识别 UTF-8 / UTF-16 / GBK / GB18030 等编码，支付宝与银行导出的中文账单 CSV 可直接转换为 XLSX。

**Q：便携版可以只复制主程序 exe 吗？**

A：不可以。请解压整个文件夹，保留同目录的 bin/ffmpeg 与 resources/pdfium.dll，否则音视频与 PDF 功能不可用。

**Q：为什么不支持 HEIC 与 WPS 私有格式？**

A：随包 ffmpeg 不含 HEIF 封装器，WPS 私有二进制格式（.wps/.et/.dps 等）缺乏可靠开源解码器，因此不作为支持输入展示，避免产生「改扩展名」的假成功。

## 路线图

- 持续扩充实测格式矩阵与中文编码兼容覆盖
- 批量任务预设与转换历史记录
- 评估可选 OCR 支持（扫描件 PDF → 可编辑文本）
- 评估 macOS / Linux 跨平台构建

## 许可证

[GPL-3.0](LICENSE)。可自由使用、修改、分发；基于本项目的衍生作品必须以同样的
GPL-3.0 协议开源。
