//! 前后端共用的数据模型（字段统一 camelCase，方便前端直接使用）

use serde::{Deserialize, Serialize};

/// 单个可选输出格式
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatOption {
    /// 扩展名，例如 png / mp3 / zip
    pub format: String,
    /// 展示名，例如「PNG · 透明背景无损图」
    pub label: String,
    /// 简短说明
    pub description: String,
    /// 归属模块：图片 / 文本 / PDF / 文档 / 音视频 / 压缩包
    pub group: String,
}

impl FormatOption {
    pub fn new(format: &str, group: &str, description: &str) -> Self {
        let label = if description.is_empty() {
            format!(".{format}")
        } else {
            format!(".{format} · {description}")
        };
        Self {
            format: format.to_string(),
            label,
            description: description.to_string(),
            group: group.to_string(),
        }
    }
}

/// 加入队列的文件
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileEntry {
    pub id: String,
    pub path: String,
    pub name: String,
    pub extension: String,
    pub category: String,
    pub category_label: String,
    pub size: u64,
    pub size_human: String,
    /// 格式转换模式下该文件支持的目标
    pub outputs: Vec<FormatOption>,
    /// 按目标大小压缩模式下该文件支持的目标
    pub compress_outputs: Vec<FormatOption>,
    /// 该文件自身的额外提示（例如缺少 HEIC 解码器）
    pub note: Option<String>,
}

/// 运行环境探测结果
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnvStatus {
    pub ffmpeg: bool,
    pub ffprobe: bool,
    pub libreoffice: bool,
    pub pdf_render: bool,
    pub ffmpeg_version: Option<String>,
}

/// 一次批量任务请求
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRequest {
    pub files: Vec<String>,
    pub output_dir: String,
    pub target_format: String,
    /// convert | compress
    pub mode: String,
    /// 压缩模式下的目标字节数
    #[serde(default)]
    pub target_bytes: u64,
}

/// 单文件进度事件
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    pub job_id: String,
    pub overall: u32,
    pub file_index: usize,
    pub file_total: usize,
    pub file_name: String,
    pub file_percent: u32,
    pub message: String,
}

/// 失败明细
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FailureItem {
    pub name: String,
    pub reason: String,
}

/// 任务结束事件
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FinishedPayload {
    pub job_id: String,
    pub mode: String,
    pub total: usize,
    pub success: usize,
    pub failures: Vec<FailureItem>,
    pub output_dir: String,
    pub elapsed_ms: u64,
    pub target_bytes: u64,
    /// 成功产出的文件路径，用于「打开文件」
    pub produced: Vec<String>,
}

/// 应用设置
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub last_format: String,
    pub last_dir: String,
    pub last_file_dir: String,
    pub last_mode: String,
    pub last_target: String,
    pub last_unit: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            last_format: String::new(),
            last_dir: String::new(),
            last_file_dir: String::new(),
            last_mode: "convert".into(),
            last_target: "2.0".into(),
            last_unit: "MB".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub risk_statement: String,
    pub libreoffice_url: String,
}
