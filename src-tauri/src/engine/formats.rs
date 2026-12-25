//! 格式分类、说明文案、体积换算 —— 与旧版 file_helper.py 一一对应

use std::path::Path;

pub const RISK_STATEMENT: &str =
    "本软件为个人制作，仅供学习交流使用，请勿传播或用于商业用途。使用所产生的一切后果由使用者自行承担。";
pub const LIBREOFFICE_URL: &str = "https://www.libreoffice.org/download/";
pub const APP_VERSION: &str = "3.0.0";

pub const IMAGE_EXT: &[&str] = &[
    // heic / heif 需要 libheif（image 无该 feature，随包 ffmpeg 无 heif demuxer），暂不作为支持输入宣传
    "avif", "bmp", "gif", "jpeg", "jpg", "png", "tif", "tiff", "webp", "ico", "svg",
];
pub const TEXT_EXT: &[&str] = &[
    "txt", "md", "markdown", "html", "htm", "json", "csv", "xml", "yaml", "yml", "log", "ini",
    "cfg", "conf", "tsv",
];
pub const DOCUMENT_EXT: &[&str] = &["doc", "docx", "odt", "rtf"];
pub const SPREADSHEET_EXT: &[&str] = &["xls", "xlsx", "xlsm", "ods", "csv", "tsv"];
pub const PRESENTATION_EXT: &[&str] = &["ppt", "pptx", "odp"];
pub const AUDIO_EXT: &[&str] = &[
    "aac", "flac", "m4a", "mp3", "ogg", "opus", "wav", "wma", "ape", "aiff",
];
pub const VIDEO_EXT: &[&str] = &[
    "avi", "flv", "m4v", "mkv", "mov", "mp4", "webm", "wmv", "mts", "m2ts", "ts", "mpg", "mpeg",
];

pub fn extension(path: &str) -> String {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
}

pub fn stem(path: &str) -> String {
    Path::new(path)
        .file_stem()
        .and_then(|e| e.to_str())
        .unwrap_or("output")
        .to_string()
}

pub fn file_name(path: &str) -> String {
    Path::new(path)
        .file_name()
        .and_then(|e| e.to_str())
        .unwrap_or(path)
        .to_string()
}

pub fn detect_category(path: &str) -> &'static str {
    let ext = extension(path);
    if ext.is_empty() {
        return "other";
    }
    if IMAGE_EXT.contains(&ext.as_str()) {
        "image"
    } else if ext == "pdf" {
        "pdf"
    } else if DOCUMENT_EXT.contains(&ext.as_str()) {
        "document"
    } else if SPREADSHEET_EXT.contains(&ext.as_str()) {
        "spreadsheet"
    } else if PRESENTATION_EXT.contains(&ext.as_str()) {
        "presentation"
    } else if AUDIO_EXT.contains(&ext.as_str()) {
        "audio"
    } else if VIDEO_EXT.contains(&ext.as_str()) {
        "video"
    } else if TEXT_EXT.contains(&ext.as_str()) {
        "text"
    } else if ext == "zip" {
        "archive"
    } else {
        "other"
    }
}

pub fn category_label(category: &str) -> &'static str {
    match category {
        "image" => "图片",
        "text" => "文本",
        "document" => "Word/WPS 文档",
        "spreadsheet" => "Excel/WPS 表格",
        "presentation" => "PPT/WPS 演示",
        "pdf" => "PDF",
        "audio" => "音频",
        "video" => "视频",
        "archive" => "压缩包",
        _ => "其他文件",
    }
}

pub fn human_size(size: u64) -> String {
    let mut value = size as f64;
    for unit in ["B", "KB", "MB", "GB"] {
        if value < 1024.0 {
            return format!("{value:.1} {unit}");
        }
        value /= 1024.0;
    }
    format!("{value:.1} TB")
}

pub fn format_description(fmt: &str) -> &'static str {
    match fmt.to_ascii_lowercase().as_str() {
        "png" => "透明背景无损图",
        "jpg" | "jpeg" => "通用压缩照片",
        "webp" => "谷歌高压缩比图",
        "gif" => "动图 / 表情包",
        "avif" => "新一代超压缩图",
        "heic" | "heif" => "苹果手机照片",
        "tif" | "tiff" => "印刷 / 专业高清图",
        "bmp" => "Windows 无压缩位图",
        "ico" => "软件图标格式",
        "svg" => "矢量图标 / 插画",
        "txt" => "纯文本通用格式",
        "md" | "markdown" => "Markdown 笔记文档",
        "html" | "htm" => "网页源码格式",
        "json" => "数据交换 / 接口格式",
        "csv" => "表格数据 / Excel 导入",
        "xml" => "结构化数据存储",
        "yaml" | "yml" => "配置文件 / 易读数据",
        "log" => "日志记录文件",
        "ini" => "Windows 配置文件",
        "pdf" => "文档 / 打印通用格式",
        "mp3" => "通用有损压缩 / 分离音频",
        "wav" => "无损无压缩音频",
        "flac" => "无损压缩高品质",
        "m4a" => "苹果 / 高效音频",
        "aac" => "高效压缩 / 音质好",
        "ogg" => "开源免费音频",
        "opus" => "超低延迟通话",
        "wma" => "Windows 媒体音频",
        "ape" => "无损高保真音频",
        "aiff" => "苹果专业音频",
        "mp4" => "通用兼容最好",
        "webm" => "网页 / 开源视频",
        "mkv" => "多音轨 / 字幕封装",
        "mov" => "苹果 / QuickTime",
        "avi" => "经典 Windows 视频",
        "flv" => "旧版网页视频",
        "wmv" => "Windows 媒体视频",
        "m4v" => "苹果视频格式",
        "mpg" | "mpeg" => "MPEG 压缩视频",
        "doc" => "旧版 Word 文档",
        "docx" => "新版 Word 文档",
        "odt" => "OpenDocument 文本文档",
        "rtf" => "富文本格式",
        "wpd" => "WordPerfect 文档",
        "wps" => "金山 WPS 文档",
        "wpt" => "WPS 文档模板",
        "xls" => "旧版 Excel 表格",
        "xlsx" => "新版 Excel 表格",
        "xlsm" => "带宏 Excel 表格",
        "ods" => "OpenDocument 表格",
        "tsv" => "制表符分隔数据",
        "et" => "金山 WPS 表格",
        "ett" => "WPS 表格模板",
        "ppt" => "旧版 PPT 演示",
        "pptx" => "新版 PPT 演示",
        "odp" => "OpenDocument 演示",
        "dps" => "金山 WPS 演示",
        "dpt" => "WPS 演示模板",
        "zip" => "通用压缩包格式",
        _ => "",
    }
}

/// 解析「数值 + 单位」为字节数；非法输入返回 0
/// （前端已自行换算，这里保留给测试与后续设置项）
#[allow(dead_code)]
pub fn parse_size(value: &str, unit: &str) -> u64 {
    let num: f64 = match value.trim().parse() {
        Ok(v) => v,
        Err(_) => return 0,
    };
    if !(num > 0.0) || !num.is_finite() {
        return 0;
    }
    let factor: f64 = match unit.trim().to_ascii_uppercase().as_str() {
        "B" => 1.0,
        "KB" => 1024.0,
        "GB" => 1024.0 * 1024.0 * 1024.0,
        _ => 1024.0 * 1024.0,
    };
    let bytes = num * factor;
    if bytes > u64::MAX as f64 {
        return 0;
    }
    bytes as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("2", "MB"), 2 * 1024 * 1024);
        assert_eq!(parse_size("500", "kb"), 500 * 1024);
        assert_eq!(parse_size("abc", "MB"), 0);
        assert_eq!(parse_size("-1", "MB"), 0);
        assert_eq!(human_size(1536), "1.5 KB");
    }

    #[test]
    fn categories() {
        assert_eq!(detect_category("a.PNG"), "image");
        assert_eq!(detect_category("a.docx"), "document");
        assert_eq!(detect_category("a.mp4"), "video");
        assert_eq!(detect_category("a.unknown"), "other");
    }
}
