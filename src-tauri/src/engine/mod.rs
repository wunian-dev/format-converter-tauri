//! 引擎统一分派：格式矩阵查询 + 转换 / 压缩单文件派发

pub mod binaries;
pub mod compress;
pub mod formats;
pub mod image_conv;
pub mod media_conv;
pub mod office_conv;
pub mod ooxml;
pub mod pathutil;
pub mod pdf_conv;
pub mod process;
pub mod text_conv;

use std::path::Path;
use std::sync::atomic::AtomicBool;

use binaries::Binaries;
use crate::model::FormatOption;

#[cfg(test)]
mod matrix_test;

#[cfg(test)]
mod office_matrix_test;

/// 目标格式归一：jpeg→jpg、tif→tiff，统一输出扩展名
pub fn normalize_target(format: &str) -> String {
    match format.trim().to_ascii_lowercase().as_str() {
        "jpeg" => "jpg".to_string(),
        "tif" => "tiff".to_string(),
        other => other.to_string(),
    }
}

fn group_of(category: &str) -> &'static str {
    match category {
        "image" => "图片",
        "text" => "文本",
        "pdf" => "PDF",
        "document" | "spreadsheet" | "presentation" => "文档",
        "audio" | "video" => "音视频",
        "archive" => "压缩包",
        _ => "文件",
    }
}

fn make_options(formats: &[&str], group: &str) -> Vec<FormatOption> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for raw in formats {
        let fmt = normalize_target(raw);
        if seen.contains(&fmt) {
            continue;
        }
        seen.push(fmt.clone());
        out.push(FormatOption::new(&fmt, group, formats::format_description(&fmt)));
    }
    out
}

fn normalize_list(list: &[&str]) -> Vec<String> {
    let mut seen = Vec::new();
    let mut out = Vec::new();
    for raw in list {
        let fmt = normalize_target(raw);
        if !seen.contains(&fmt) {
            seen.push(fmt.clone());
            out.push(fmt);
        }
    }
    out
}

/// 格式转换模式：该输入文件支持的目标格式
pub fn outputs_for(path: &str, has_office: bool) -> Vec<FormatOption> {
    let ext = formats::extension(path);
    let category = formats::detect_category(path);
    let group = group_of(category);

    match category {
        "image" => {
            let list = normalize_list(image_conv::IMAGE_TARGETS);
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, group)
        }
        "text" => {
            let list = normalize_list(&text_conv::supported_outputs(&ext));
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, group)
        }
        "pdf" => {
            // 去掉 jpeg 重复项与无意义的 pdf→pdf
            let list: Vec<String> = normalize_list(pdf_conv::PDF_TARGETS)
                .into_iter()
                .filter(|f| f != "pdf")
                .collect();
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, group)
        }
        "document" | "spreadsheet" | "presentation" => {
            let mut list = office_conv::outputs(&ext, has_office);
            // csv / tsv 同时属于文本矩阵，补充 txt / json 等真实可转方向
            if ext == "csv" || ext == "tsv" {
                for extra in text_conv::supported_outputs(&ext) {
                    let normalized = normalize_target(extra);
                    if !list.iter().any(|x| normalize_target(x) == normalized) {
                        list.push(normalized);
                    }
                }
            }
            let list = normalize_list(&list.iter().map(|s| s.as_str()).collect::<Vec<_>>());
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, group)
        }
        "audio" | "video" => {
            let list = normalize_list(&media_conv::outputs(&ext));
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, group)
        }
        "archive" => make_options(&["zip"], group),
        _ => Vec::new(),
    }
}

/// 按目标大小压缩模式：该输入文件支持的输出格式
pub fn compress_outputs_for(path: &str) -> Vec<FormatOption> {
    let ext = formats::extension(path);
    let category = formats::detect_category(path);
    match category {
        "image" => make_options(&["jpg", "png", "webp", "avif"], "图片"),
        "audio" | "video" => {
            let list = normalize_list(&media_conv::compress_outputs(&ext));
            let refs: Vec<&str> = list.iter().map(|s| s.as_str()).collect();
            make_options(&refs, "音视频")
        }
        _ => Vec::new(),
    }
}

/// 单文件格式转换。`output` 由调用方用 `pathutil::unique_output` 事先定好。
pub fn convert_one(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ext = formats::extension(input);
    let category = formats::detect_category(input);
    let target = normalize_target(format);

    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err("任务已取消".into());
    }

    match category {
        "image" => image_conv::convert(input, output, &target, bins, progress),
        "text" => text_conv::convert(input, output, &target, progress),
        "pdf" => pdf_conv::convert(input, output, &target, bins, progress),
        "document" | "presentation" => {
            office_conv::convert(input, output, &target, bins, cancel, progress)
        }
        "spreadsheet" => {
            // csv / tsv 的文本类目标走文本引擎，其余走 Office
            if (ext == "csv" || ext == "tsv") && matches!(target.as_str(), "txt" | "json" | "csv") {
                text_conv::convert(input, output, &target, progress)
            } else {
                office_conv::convert(input, output, &target, bins, cancel, progress)
            }
        }
        "audio" | "video" => media_conv::convert(input, output, &target, bins, cancel, progress),
        "archive" => {
            if target != "zip" {
                return Err(format!("压缩包仅支持输出 zip，当前目标：{target}"));
            }
            std::fs::copy(input, output).map_err(|e| format!("保存 ZIP 失败：{e}"))?;
            progress(100, "转换完成");
            Ok("压缩包已保存".into())
        }
        _ => Err(format!("暂不支持的输入格式：{ext}")),
    }
}

/// 单文件按目标大小压缩
pub fn compress_one(
    input: &str,
    output: &Path,
    target_bytes: u64,
    format: &str,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let category = formats::detect_category(input);
    let target = normalize_target(format);

    if cancel.load(std::sync::atomic::Ordering::Relaxed) {
        return Err("任务已取消".into());
    }

    match category {
        "image" => compress::compress_image(input, output, target_bytes, &target, bins, progress),
        "video" => {
            compress::compress_video(input, output, target_bytes, &target, bins, cancel, progress)
        }
        "audio" => {
            compress::compress_audio(input, output, target_bytes, &target, bins, cancel, progress)
        }
        _ => Err("该文件类型不支持按目标大小压缩（仅图片 / 动图 / 音视频）".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::AtomicBool;

    #[test]
    fn normalize() {
        assert_eq!(normalize_target("JPEG"), "jpg");
        assert_eq!(normalize_target("tif"), "tiff");
        assert_eq!(normalize_target("png"), "png");
    }

    #[test]
    fn image_outputs() {
        let list = outputs_for("a.png", true);
        let formats: Vec<&str> = list.iter().map(|o| o.format.as_str()).collect();
        assert!(formats.contains(&"jpg"));
        assert!(formats.contains(&"pdf"));
        assert!(!formats.contains(&"jpeg"));
    }

    #[test]
    fn csv_outputs_merge_text() {
        let list = outputs_for("a.csv", true);
        let formats: Vec<&str> = list.iter().map(|o| o.format.as_str()).collect();
        assert!(formats.contains(&"xlsx"));
        assert!(formats.contains(&"json"));
    }

    #[test]
    fn compress_matrix() {
        let img = compress_outputs_for("a.png");
        assert!(!img.is_empty());
        assert!(compress_outputs_for("a.pdf").is_empty());
        assert!(!compress_outputs_for("a.mp4").is_empty());
    }

    /// 真实文件回归：文本 / 图片 / 动图 / PDF / 目标大小压缩（缺依赖时跳过）
    #[test]
    fn real_files_regression() {
        let dir = std::env::temp_dir().join(format!("fc_reg_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bins = binaries::Binaries::detect(None);
        let cancel = AtomicBool::new(false);
        let mut noop = |_p: u32, _m: &str| {};

        // 文本 txt → html
        let txt = dir.join("note.txt");
        std::fs::write(&txt, "标题\n\n第一行\n第二行").unwrap();
        let html = dir.join("note.html");
        convert_one(txt.to_str().unwrap(), &html, "html", &bins, &cancel, &mut noop)
            .expect("txt→html");
        assert!(std::fs::read_to_string(&html).unwrap().contains("第一行"));

        // PNG → PDF（自写编码器）
        let rgba = compress::solid_image(40, 30);
        let png = dir.join("solid.png");
        rgba.save_with_format(&png, image::ImageFormat::Png).unwrap();
        let pdf = dir.join("solid.pdf");
        convert_one(png.to_str().unwrap(), &pdf, "pdf", &bins, &cancel, &mut noop)
            .expect("png→pdf");
        assert!(pdf.is_file());

        // PDF → PNG 回读（需要 pdfium.dll）
        if bins.has_pdf() {
            let page = dir.join("solid_out.png");
            convert_one(pdf.to_str().unwrap(), &page, "png", &bins, &cancel, &mut noop)
                .expect("pdf→png");
            assert!(page.is_file());
        }

        // 图片按大小压缩（转 JPG 逼近 800 B）
        let compressed = dir.join("solid_small.jpg");
        compress_one(
            png.to_str().unwrap(),
            &compressed,
            800,
            "jpg",
            &bins,
            &cancel,
            &mut noop,
        )
        .expect("png 按目标压缩为 jpg");
        assert!(compressed.is_file());
        assert!(std::fs::metadata(&compressed).unwrap().len() <= 800);

        // 视频 → GIF + 视频压缩（需要 ffmpeg，生成 1 秒测试片源）
        if let Some(ffmpeg) = bins.ffmpeg.clone() {
            let sample = dir.join("clip.mp4");
            let args = vec![
                "-y".to_string(),
                "-f".into(),
                "lavfi".into(),
                "-i".into(),
                "testsrc=size=320x240:rate=10:duration=1".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                sample.to_string_lossy().to_string(),
            ];
            let (ok, log) = process::run_capture(&ffmpeg, &args, 60).unwrap();
            assert!(ok, "生成测试视频失败：{log}");

            let gif = dir.join("clip.gif");
            convert_one(
                sample.to_str().unwrap(),
                &gif,
                "gif",
                &bins,
                &cancel,
                &mut noop,
            )
            .expect("mp4→gif");
            assert!(gif.is_file());

            let small = dir.join("clip_small.mp4");
            compress_one(
                sample.to_str().unwrap(),
                &small,
                200_000,
                "mp4",
                &bins,
                &cancel,
                &mut noop,
            )
            .expect("视频按目标压缩");
            assert!(small.is_file());
            assert!(std::fs::metadata(&small).unwrap().len() <= 200_000 + 2048);
        }

        let _ = std::fs::remove_dir_all(&dir);
    }

    /// 端到端冒烟：PNG → JPG 走完整 convert_one 分派
    #[test]
    fn convert_png_to_jpg_smoke() {
        let dir = std::env::temp_dir().join(format!("fc_smoke_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let src = dir.join("solid.png");
        let dst = dir.join("solid_out.jpg");
        let rgba = compress::solid_image(32, 24);
        rgba
            .save_with_format(&src, image::ImageFormat::Png)
            .unwrap();

        let bins = binaries::Binaries::detect(None);
        let cancel = AtomicBool::new(false);
        let mut last = 0u32;
        let mut progress = |p: u32, _: &str| last = p;
        let message = convert_one(
            src.to_str().unwrap(),
            &dst,
            "jpg",
            &bins,
            &cancel,
            &mut progress,
        )
        .expect("png→jpg 应当成功");
        assert!(dst.is_file());
        assert!(last >= 100);
        assert!(!message.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
