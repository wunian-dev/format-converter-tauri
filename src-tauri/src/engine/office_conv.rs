//! Office 文档转换：优先用 LibreOffice；docx / xlsx 的常见方向用原生实现兜底

use std::path::Path;
use std::sync::atomic::AtomicBool;

use super::binaries::Binaries;
use super::ooxml;
use super::process::run_capture;
use super::{formats, text_conv};

pub const WRITER_IN: &[&str] = &["doc", "docx", "odt", "rtf"];
pub const CALC_IN: &[&str] = &["xls", "xlsx", "xlsm", "ods", "csv", "tsv"];
pub const IMPRESS_IN: &[&str] = &["ppt", "pptx", "odp"];

fn component(ext: &str) -> Option<&'static str> {
    if WRITER_IN.contains(&ext) {
        Some("writer")
    } else if CALC_IN.contains(&ext) {
        Some("calc")
    } else if IMPRESS_IN.contains(&ext) {
        Some("impress")
    } else {
        None
    }
}

fn component_outputs(component: &str) -> Vec<&'static str> {
    match component {
        "writer" => vec!["pdf", "docx", "odt", "rtf", "txt", "html", "md", "png", "jpg"],
        "calc" => vec!["pdf", "xlsx", "ods", "csv", "png", "jpg"],
        "impress" => vec!["pdf", "pptx", "odp", "png", "jpg"],
        _ => vec![],
    }
}

/// 不装 LibreOffice 也能做的原生方向
fn native_outputs(ext: &str) -> Vec<&'static str> {
    match ext {
        "docx" => vec!["txt", "md", "html"],
        "xlsx" | "xlsm" => vec!["csv"],
        "csv" | "tsv" => vec!["xlsx"],
        _ => vec![],
    }
}

pub fn outputs(ext: &str, has_office: bool) -> Vec<String> {
    let mut result: Vec<String> = native_outputs(ext)
        .iter()
        .map(|s| s.to_string())
        .collect();
    if has_office {
        if let Some(comp) = component(ext) {
            for item in component_outputs(comp) {
                if !result.iter().any(|existing| existing == item) {
                    result.push(item.to_string());
                }
            }
        }
    }
    result
}

fn is_native_path(ext: &str, target: &str) -> bool {
    match (ext, target) {
        ("docx", "txt") | ("docx", "md") => true,
        ("docx", "html") => true,
        ("xlsx" | "xlsm", "csv") => true,
        ("csv" | "tsv", "xlsx") => true,
        ("tsv", "csv") => true,
        _ => false,
    }
}

fn docx_to_text_lines(input: &str) -> Result<Vec<String>, String> {
    ooxml::read_docx_lines(Path::new(input))
}

fn native_convert(
    input: &str,
    output: &Path,
    format: &str,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ext = formats::extension(input);
    match (ext.as_str(), format) {
        ("docx", "txt") => {
            progress(40, "正在解析文档结构...");
            let lines = docx_to_text_lines(input)?;
            std::fs::write(output, lines.join("\r\n").as_bytes())
                .map_err(|e| format!("写入文本失败：{e}"))?;
            progress(100, "转换完成");
            Ok("文档转换成功（保留段落结构）".into())
        }
        ("docx", "md") => {
            progress(40, "正在解析文档结构...");
            let lines = docx_to_text_lines(input)?;
            let md = lines
                .iter()
                .map(|line| {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        String::new()
                    } else {
                        trimmed.to_string()
                    }
                })
                .collect::<Vec<_>>()
                .join("\n\n");
            std::fs::write(output, md.as_bytes()).map_err(|e| format!("写入 Markdown 失败：{e}"))?;
            progress(100, "转换完成");
            Ok("文档转换成功".into())
        }
        ("docx", "html") => {
            progress(40, "正在解析文档结构...");
            let lines = docx_to_text_lines(input)?;
            let body = lines
                .iter()
                .filter(|line| !line.trim().is_empty())
                .map(|line| format!("<p>{}</p>", text_conv::escape_html_public(line.trim())))
                .collect::<Vec<_>>()
                .join("\n");
            let html = format!(
                "<!DOCTYPE html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n\
                 <style>body{{max-width:820px;margin:48px auto;padding:0 24px;font:16px/1.8 -apple-system,'Segoe UI','Microsoft YaHei UI',sans-serif;color:#23262B}}p{{margin:0 0 .8em}}</style>\n\
                 </head>\n<body>\n{body}\n</body>\n</html>",
                text_conv::escape_html_public(&formats::stem(input))
            );
            std::fs::write(output, html.as_bytes()).map_err(|e| format!("写入 HTML 失败：{e}"))?;
            progress(100, "转换完成");
            Ok("文档转换成功".into())
        }
        ("xlsx" | "xlsm", "csv") => {
            progress(40, "正在读取表格数据...");
            let rows = ooxml::read_xlsx_rows(Path::new(input))?;
            if rows.is_empty() {
                return Err("表格没有可导出的内容".into());
            }
            let csv_text = ooxml::rows_to_csv(&rows);
            let mut bytes = vec![0xEF, 0xBB, 0xBF];
            bytes.extend_from_slice(csv_text.as_bytes());
            std::fs::write(output, bytes).map_err(|e| format!("写入 CSV 失败：{e}"))?;
            progress(100, "转换完成");
            Ok(format!("表格已导出为 CSV（{} 行）", rows.len()))
        }
        ("csv" | "tsv", "xlsx") => {
            progress(40, "正在读取表格数据...");
            // 支付宝/银行导出的中文 CSV 多为 GBK/GB18030，统一走编码探测解码
            let text = text_conv::read_text(input)?;
            let delimiter = if ext == "tsv" { b'\t' } else { b',' };
            let mut reader = csv::ReaderBuilder::new()
                .has_headers(false)
                .flexible(true)
                .delimiter(delimiter)
                .from_reader(text.as_bytes());
            let mut rows: Vec<Vec<String>> = Vec::new();
            for record in reader.records() {
                let record = record.map_err(|e| format!("解析表格失败：{e}"))?;
                rows.push(record.iter().map(|s| s.to_string()).collect());
            }
            if rows.is_empty() {
                return Err("表格没有可导出的内容".into());
            }
            ooxml::write_xlsx_rows(&rows, output)?;
            progress(100, "转换完成");
            Ok(format!("表格已转换为 XLSX（{} 行）", rows.len()))
        }
        ("tsv", "csv") => text_conv::convert(input, output, "csv", progress),
        _ => Err("不支持的原生文档转换方向".into()),
    }
}

fn run_libreoffice(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let soffice = bins
        .soffice()
        .ok_or_else(|| "未找到 LibreOffice，请安装后重试（也可以用 txt / md / csv 等原生方向）".to_string())?;
    // 并发池下多个任务可能同一毫秒启动，仅靠毫秒时间戳会共用临时目录和 profile 导致互踩
    static LO_SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let seq = LO_SEQ.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let temp_dir = std::env::temp_dir().join(format!(
        "fc_lo_{}_{}_{}_{}",
        std::process::id(),
        nanos,
        seq,
        std::thread::current().name().unwrap_or("worker")
    ));
    std::fs::create_dir_all(&temp_dir).map_err(|e| format!("创建临时目录失败：{e}"))?;
    // LibreOffice 读 CSV/TSV 时依赖系统 locale 猜测编码，中文账单（GBK/GB18030）易乱码；
    // 先用统一编码探测器转写成带 UTF-8 BOM 的同名暂存文件再交给 LO。
    let input_ext = formats::extension(input);
    let lo_input = if matches!(input_ext.as_str(), "csv" | "tsv") {
        let text = match text_conv::read_text(input) {
            Ok(text) => text,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&temp_dir);
                return Err(e);
            }
        };
        let staged = temp_dir.join(format!("{}.{}", formats::stem(input), input_ext));
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(text.as_bytes());
        if let Err(e) = std::fs::write(&staged, bytes).map_err(|e| format!("准备表格输入失败：{e}")) {
            let _ = std::fs::remove_dir_all(&temp_dir);
            return Err(e);
        }
        staged.to_string_lossy().to_string()
    } else {
        input.to_string()
    };
    let profile = temp_dir.join("profile");
    let profile_uri = format!(
        "file:///{}",
        profile.to_string_lossy().replace('\\', "/")
    );

    let request_ext = if format == "jpeg" { "jpg" } else { format };
    let convert_to = if request_ext == "csv" {
        "csv:Text - txt - csv (StarCalc):44,34,76".to_string()
    } else {
        request_ext.to_string()
    };

    let mut converted: Option<std::path::PathBuf> = None;
    let mut last_log = String::new();
    for attempt in 0..2 {
        progress(30 + attempt * 20, "正在调用 LibreOffice 转换...");
        let args = vec![
            format!("-env:UserInstallation={profile_uri}"),
            "--headless".to_string(),
            "--norestore".to_string(),
            "--convert-to".to_string(),
            convert_to.clone(),
            "--outdir".to_string(),
            temp_dir.to_string_lossy().to_string(),
            lo_input.clone(),
        ];
        match run_capture(soffice, &args, 180) {
            Ok((_, log)) => last_log = log,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&temp_dir);
                return Err(e);
            }
        }
        converted = find_output(&temp_dir, &formats::stem(input), formats::file_name(input).as_str(), request_ext);
        if converted.is_some() {
            break;
        }
    }

    let result = match converted {
        Some(path) => {
            progress(85, "正在处理输出...");
            std::fs::copy(&path, output).map_err(|e| format!("保存输出失败：{e}"))?;
            progress(100, "转换完成");
            Ok("文档转换成功".to_string())
        }
        None => {
            let detail: String = last_log.trim().chars().rev().take(200).collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            Err(format!(
                "转换失败，未生成输出文件{}",
                if detail.is_empty() {
                    String::new()
                } else {
                    format!("：{detail}")
                }
            ))
        }
    };
    let _ = std::fs::remove_dir_all(&temp_dir);
    result
}

fn find_output(
    dir: &Path,
    base: &str,
    source_name: &str,
    request_ext: &str,
) -> Option<std::path::PathBuf> {
    let exact = dir.join(format!("{base}.{request_ext}"));
    if exact.is_file() {
        return Some(exact);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if name == source_name {
            continue;
        }
        if path.file_stem().and_then(|s| s.to_str()) == Some(base) && name.ends_with(request_ext) {
            return Some(path);
        }
    }
    None
}

pub fn convert(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    _cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ext = formats::extension(input);
    if is_native_path(&ext, format) {
        return native_convert(input, output, format, progress);
    }
    if component(&ext).is_none() {
        return Err(format!("不支持的输入格式：{ext}"));
    }
    run_libreoffice(input, output, format, bins, progress)
}

pub fn needs_libreoffice(input: &str, format: &str) -> bool {
    let ext = formats::extension(input);
    if is_native_path(&ext, format) {
        return false;
    }
    component(&ext).is_some()
}
