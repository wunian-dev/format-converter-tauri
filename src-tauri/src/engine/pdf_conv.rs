//! PDF 转换：渲染为图片、提取文本 / HTML、生成 docx / xlsx
//! 底层使用 pdfium（随程序分发的 pdfium.dll），无需安装 Adobe / Office

use std::path::Path;

use pdfium_render::prelude::*;

use super::binaries::Binaries;
use super::ooxml;
use super::pathutil::ensure_unique;
use super::{formats, image_conv};

pub const PDF_TARGETS: &[&str] = &["png", "jpg", "jpeg", "txt", "html", "docx", "xlsx", "pdf"];

static PDFIUM_INSTANCE: std::sync::OnceLock<Result<Pdfium, String>> = std::sync::OnceLock::new();

/// pdfium-render 内部用全局 OnceCell 绑定库（只允许 bind 一次），且 Pdfium Drop 在引用归零时销毁库。
/// 因此必须全局单例持有、永不提前 Drop；`thread_safe` 特性内部用全局互斥锁串行化所有 FPDF 调用。
fn with_pdfium<T, F>(bins: &Binaries, action: F) -> Result<T, String>
where
    F: FnOnce(&Pdfium) -> Result<T, String>,
{
    let entry = PDFIUM_INSTANCE.get_or_init(|| {
        let dll = bins.pdfium.as_ref().ok_or_else(|| {
            "缺少 PDF 渲染组件 pdfium.dll，请把它放到程序目录的 resources 文件夹".to_string()
        })?;
        Pdfium::bind_to_library(dll.to_string_lossy().to_string())
            .map(Pdfium::new)
            .map_err(|e| format!("加载 pdfium 失败：{e}"))
    });
    match entry {
        Ok(pdfium) => action(pdfium),
        Err(err) => Err(err.clone()),
    }
}

fn open_document<'a>(pdfium: &'a Pdfium, input: &str) -> Result<PdfDocument<'a>, String> {
    pdfium
        .load_pdf_from_file(input, None)
        .map_err(|e| format!("打开 PDF 失败：{e}"))
}

fn page_text(page: &PdfPage) -> String {
    page.text()
        .map(|text| text.all())
        .unwrap_or_default()
        .replace("\r\n", "\n")
}

pub fn convert(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let target = if format == "jpeg" { "jpg" } else { format };
    match target {
        "png" | "jpg" => to_images(input, output, target, bins, progress),
        "txt" => to_text(input, output, bins, progress),
        "html" => to_html(input, output, bins, progress),
        "docx" | "xlsx" => to_office(input, output, target, bins, progress),
        "pdf" => {
            progress(40, "正在复制 PDF...");
            std::fs::copy(input, output).map_err(|e| format!("保存 PDF 失败：{e}"))?;
            progress(100, "转换完成");
            Ok("PDF 已保存".into())
        }
        other => Err(format!("暂不支持的 PDF 目标格式：{other}")),
    }
}

fn to_images(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    with_pdfium(bins, |pdfium| {
        let document = open_document(pdfium, input)?;
        let total = document.pages().len() as usize;
        if total == 0 {
            return Err("PDF 没有可渲染的页面".into());
        }
        let stem = formats::stem(input);

        for index in 0..total {
            let page = document
                .pages()
                .get(index as i32)
                .map_err(|e| format!("读取第 {} 页失败：{e}", index + 1))?;
            let percent = ((index as f32 / total as f32) * 80.0) as u32 + 10;
            progress(percent, &format!("正在渲染第 {}/{} 页...", index + 1, total));

            // 200 DPI 输出，兼顾清晰度与体积
            let target_width = (page.width().value * 200.0 / 72.0).round() as i32;
            let config = PdfRenderConfig::new().set_target_width(target_width.max(200));
            let image = page
                .render_with_config(&config)
                .map_err(|e| format!("渲染第 {} 页失败：{e}", index + 1))?
                .as_image()
                .map_err(|e| format!("转换第 {} 页位图失败：{e}", index + 1))?;

            let target_path = if total == 1 {
                output.to_path_buf()
            } else {
                ensure_unique(&output.with_file_name(format!(
                    "{stem}_page{}.{format}",
                    index + 1
                )))
            };
            if format == "png" {
                image
                    .save_with_format(&target_path, image::ImageFormat::Png)
                    .map_err(|e| format!("保存图片失败：{e}"))?;
            } else {
                image_conv::write_pdf_page_jpeg(&image, &target_path)?;
            }
        }
        progress(100, "转换完成");
        if total == 1 {
            Ok("PDF 已转换为 1 张图片".into())
        } else {
            Ok(format!("PDF 已转换为 {total} 张图片"))
        }
    })
}

fn to_text(
    input: &str,
    output: &Path,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    with_pdfium(bins, |pdfium| {
        let document = open_document(pdfium, input)?;
        let total = document.pages().len() as usize;
        let mut parts: Vec<String> = Vec::with_capacity(total);
        for index in 0..total {
            let page = document
                .pages()
                .get(index as i32)
                .map_err(|e| format!("读取第 {} 页失败：{e}", index + 1))?;
            progress(
                ((index as f32 / total.max(1) as f32) * 80.0) as u32 + 10,
                &format!("正在提取第 {}/{} 页文本...", index + 1, total),
            );
            parts.push(page_text(&page));
        }
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(parts.join("\n\n").as_bytes());
        std::fs::write(output, bytes).map_err(|e| format!("写入文本失败：{e}"))?;
        progress(100, "转换完成");
        Ok(format!("已提取 PDF 文本（{total} 页）"))
    })
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn to_html(
    input: &str,
    output: &Path,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    with_pdfium(bins, |pdfium| {
        let document = open_document(pdfium, input)?;
        let total = document.pages().len() as usize;
        let mut pages: Vec<String> = Vec::with_capacity(total);
        for index in 0..total {
            let page = document
                .pages()
                .get(index as i32)
                .map_err(|e| format!("读取第 {} 页失败：{e}", index + 1))?;
            progress(
                ((index as f32 / total.max(1) as f32) * 80.0) as u32 + 10,
                &format!("正在转换第 {}/{} 页...", index + 1, total),
            );
            let text = page_text(&page);
            let mut body = String::new();
            for paragraph in text.split('\n') {
                if paragraph.trim().is_empty() {
                    continue;
                }
                body.push_str(&format!("<p>{}</p>\n", escape(paragraph.trim())));
            }
            pages.push(format!(
                "<section class=\"fc-page\" id=\"page{}\">\n{}</section>",
                index + 1,
                body
            ));
        }
        let html = format!(
            "<!DOCTYPE html>\n<html lang=\"zh-CN\">\n<head>\n<meta charset=\"utf-8\">\n<title>PDF 转 HTML</title>\n<style>\n\
             :root{{color-scheme:light}}\n\
             body{{margin:0;padding:24px;background:#EDEAE4;font:16px/1.75 -apple-system,'Segoe UI','Microsoft YaHei UI',sans-serif;color:#23262B}}\n\
             .fc-page{{max-width:820px;margin:0 auto 20px;padding:56px 64px;background:#fff;border-radius:18px;box-shadow:0 1px 2px rgba(16,24,32,.06),0 12px 32px rgba(16,24,32,.06);page-break-after:always}}\n\
             .fc-page p{{margin:0 0 .9em}}\n\
             @media print{{body{{background:#fff;padding:0}}.fc-page{{box-shadow:none;border-radius:0;margin:0;max-width:none}}}}\n\
             </style>\n</head>\n<body>\n{}\n</body>\n</html>\n",
            pages.join("\n")
        );
        std::fs::write(output, html.as_bytes()).map_err(|e| format!("写入 HTML 失败：{e}"))?;
        progress(100, "转换完成");
        Ok(format!("已转换为 HTML（{total} 页）"))
    })
}

fn to_office(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    with_pdfium(bins, |pdfium| {
        let document = open_document(pdfium, input)?;
        let total = document.pages().len() as usize;
        let mut lines: Vec<String> = Vec::new();
        for index in 0..total {
            let page = document
                .pages()
                .get(index as i32)
                .map_err(|e| format!("读取第 {} 页失败：{e}", index + 1))?;
            progress(
                ((index as f32 / total.max(1) as f32) * 80.0) as u32 + 10,
                &format!("正在提取第 {}/{} 页文本...", index + 1, total),
            );
            lines.extend(page_text(&page).split('\n').map(|s| s.to_string()));
        }
        while lines.first().map(|s| s.trim().is_empty()).unwrap_or(false) {
            lines.remove(0);
        }
        while lines.last().map(|s| s.trim().is_empty()).unwrap_or(false) {
            lines.pop();
        }
        if lines.is_empty() {
            return Err("该 PDF 没有可提取的文本（可能是扫描件）".into());
        }
        if format == "docx" {
            ooxml::write_docx(&lines, output)?;
        } else {
            ooxml::write_xlsx(&lines, output)?;
        }
        progress(100, "转换完成");
        let note = if format == "docx" {
            "（文本版，不含原始排版）"
        } else {
            "（文本版，每行一个单元格）"
        };
        Ok(format!("已转换为 {}{note}", format.to_uppercase()))
    })
}
