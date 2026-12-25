//! Tauri 命令层：参数校验、任务登记、事件转发（保持薄层，逻辑在 engine / job）

use std::path::Path;

use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;

use crate::engine::binaries::Binaries;
use crate::engine::{formats, process};
use crate::job::JobRegistry;
use crate::model::{AppInfo, EnvStatus, FileEntry, JobRequest, Settings};

fn detect_bins(app: &AppHandle) -> Binaries {
    Binaries::detect(app.path().resource_dir().ok().as_deref())
}

fn ffmpeg_version(bins: &Binaries) -> Option<String> {
    let ffmpeg = bins.ffmpeg.as_deref()?;
    let (ok, out) = process::run_capture(ffmpeg, &["-version".to_string()], 8).ok()?;
    if !ok {
        return None;
    }
    out.lines()
        .next()
        .map(|line| line.trim().trim_start_matches("ffmpeg version").trim().to_string())
        .filter(|s| !s.is_empty())
}

#[tauri::command]
pub fn probe_environment(app: AppHandle) -> EnvStatus {
    let bins = detect_bins(&app);
    EnvStatus {
        ffmpeg: bins.ffmpeg.is_some(),
        ffprobe: bins.ffprobe.is_some(),
        libreoffice: bins.soffice.is_some(),
        pdf_render: bins.has_pdf(),
        ffmpeg_version: ffmpeg_version(&bins),
    }
}

#[tauri::command]
pub fn inspect_files(app: AppHandle, paths: Vec<String>) -> Result<Vec<FileEntry>, String> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let bins = detect_bins(&app);
    let has_office = bins.soffice.is_some();
    let mut entries = Vec::with_capacity(paths.len());
    let mut skipped: Vec<String> = Vec::new();

    for (index, path) in paths.iter().enumerate() {
        let meta = std::fs::metadata(path)
            .map_err(|e| format!("无法读取文件：{path}（{e}）"))?;
        if !meta.is_file() {
            return Err(format!("不是有效文件：{path}"));
        }
        let ext = formats::extension(path);
        let category = formats::detect_category(path);
        let size = meta.len();

        let outputs = crate::engine::outputs_for(path, has_office);
        let compress_outputs = crate::engine::compress_outputs_for(path);
        // 当前环境下没有任何可执行转换方向的文件不放入队列，避免把格式交集清空
        if outputs.is_empty() && compress_outputs.is_empty() {
            skipped.push(format!("{}（.{ext}）", formats::file_name(path)));
            continue;
        }

        let mut note: Option<String> = None;
        if ext == "avif" && bins.ffmpeg.is_none() {
            note = Some("该格式需要随包 ffmpeg 解码，请确认程序目录 bin\\ffmpeg 完整".into());
        } else if matches!(category, "document" | "spreadsheet" | "presentation") {
            let needs_lo = outputs
                .iter()
                .any(|o| crate::engine::office_conv::needs_libreoffice(path, &o.format));
            if needs_lo && !has_office {
                note = Some("未检测到 LibreOffice，仅原生转换方向可用".into());
            }
        } else if category == "pdf" && !bins.has_pdf() {
            note = Some("缺少 pdfium.dll，PDF 转换不可用".into());
        }

        entries.push(FileEntry {
            id: format!("{index}-{ext}"),
            path: path.clone(),
            name: formats::file_name(path),
            extension: ext,
            category: category.to_string(),
            category_label: formats::category_label(category).to_string(),
            size,
            size_human: formats::human_size(size),
            outputs,
            compress_outputs,
            note,
        });
    }

    if entries.is_empty() && !skipped.is_empty() {
        let names = skipped
            .iter()
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("、");
        return Err(format!(
            "这些文件当前没有可用的转换方向：{names}。提示：.heic/.heif 暂未内置解码器；旧版 .doc/.xls/.ppt/.wps 等格式需安装 LibreOffice 后才能转换。"
        ));
    }
    Ok(entries)
}

#[tauri::command]
pub fn start_job(
    app: AppHandle,
    registry: State<'_, JobRegistry>,
    request: JobRequest,
) -> Result<String, String> {
    crate::job::start(app, &registry, request)
}

#[tauri::command]
pub fn cancel_job(registry: State<'_, JobRegistry>, job_id: String) -> Result<(), String> {
    registry.cancel(&job_id);
    Ok(())
}

fn settings_path(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| format!("无法定位配置目录：{e}"))?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("无法创建配置目录：{e}"))?;
    Ok(dir.join("settings.json"))
}

#[tauri::command]
pub fn load_settings(app: AppHandle) -> Result<Settings, String> {
    let path = settings_path(&app)?;
    if !path.is_file() {
        return Ok(Settings::default());
    }
    let raw = std::fs::read_to_string(&path).map_err(|e| format!("读取设置失败：{e}"))?;
    if raw.trim().is_empty() {
        return Ok(Settings::default());
    }
    serde_json::from_str(&raw).map_err(|e| format!("设置文件损坏：{e}"))
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    let path = settings_path(&app)?;
    let raw = serde_json::to_string_pretty(&settings).map_err(|e| format!("序列化设置失败：{e}"))?;
    std::fs::write(&path, raw).map_err(|e| format!("写入设置失败：{e}"))
}

#[tauri::command]
pub fn open_path(app: AppHandle, path: String) -> Result<(), String> {
    if !Path::new(&path).exists() {
        return Err(format!("路径不存在：{path}"));
    }
    app.opener()
        .open_path(path, None::<&str>)
        .map_err(|e| format!("打开失败：{e}"))
}

#[tauri::command]
pub fn reveal_path(app: AppHandle, path: String) -> Result<(), String> {
    if !Path::new(&path).exists() {
        return Err(format!("路径不存在：{path}"));
    }
    app.opener()
        .reveal_item_in_dir(path)
        .map_err(|e| format!("定位失败：{e}"))
}

#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<(), String> {
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| format!("打开链接失败：{e}"))
}

#[tauri::command]
pub fn app_info() -> AppInfo {
    AppInfo {
        version: formats::APP_VERSION.to_string(),
        risk_statement: formats::RISK_STATEMENT.to_string(),
        libreoffice_url: formats::LIBREOFFICE_URL.to_string(),
    }
}
