//! 外部依赖定位：ffmpeg / ffprobe / LibreOffice / pdfium

use std::path::{Path, PathBuf};

use super::process::which;

#[derive(Debug, Clone, Default)]
pub struct Binaries {
    pub ffmpeg: Option<PathBuf>,
    pub ffprobe: Option<PathBuf>,
    pub soffice: Option<PathBuf>,
    pub pdfium: Option<PathBuf>,
}

fn first_existing(candidates: Vec<PathBuf>) -> Option<PathBuf> {
    candidates.into_iter().find(|p| p.is_file())
}

impl Binaries {
    /// `resource_dir`：打包后为安装目录下的资源目录；开发态由调用方传入 src-tauri
    pub fn detect(resource_dir: Option<&Path>) -> Self {
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()));
        let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

        let mut ffmpeg_candidates: Vec<PathBuf> = Vec::new();
        let mut ffprobe_candidates: Vec<PathBuf> = Vec::new();
        if let Ok(custom) = std::env::var("FC_FFMPEG") {
            ffmpeg_candidates.push(PathBuf::from(custom));
        }
        if let Ok(custom) = std::env::var("FC_FFPROBE") {
            ffprobe_candidates.push(PathBuf::from(custom));
        }
        if let Some(dir) = resource_dir {
            ffmpeg_candidates.push(dir.join("bin").join("ffmpeg").join("ffmpeg.exe"));
            ffprobe_candidates.push(dir.join("bin").join("ffmpeg").join("ffprobe.exe"));
            ffmpeg_candidates.push(dir.join("ffmpeg.exe"));
            ffprobe_candidates.push(dir.join("ffprobe.exe"));
        }
        if let Some(dir) = exe_dir.as_ref() {
            ffmpeg_candidates.push(dir.join("bin").join("ffmpeg").join("ffmpeg.exe"));
            ffprobe_candidates.push(dir.join("bin").join("ffmpeg").join("ffprobe.exe"));
            ffmpeg_candidates.push(dir.join("ffmpeg.exe"));
            ffprobe_candidates.push(dir.join("ffprobe.exe"));
            // 开发态：target/debug/app.exe -> src-tauri/bin/ffmpeg
            for up in ["..", "..\\..", "..\\..\\.."] {
                let base = dir.join(up);
                ffmpeg_candidates.push(base.join("bin").join("ffmpeg").join("ffmpeg.exe"));
                ffprobe_candidates.push(base.join("bin").join("ffmpeg").join("ffprobe.exe"));
            }
        }
        ffmpeg_candidates.push(
            manifest_dir
                .join("bin")
                .join("ffmpeg")
                .join("ffmpeg.exe"),
        );
        ffprobe_candidates.push(
            manifest_dir
                .join("bin")
                .join("ffmpeg")
                .join("ffprobe.exe"),
        );

        let ffmpeg = first_existing(ffmpeg_candidates).or_else(|| which("ffmpeg"));
        let ffprobe = first_existing(ffprobe_candidates).or_else(|| which("ffprobe"));

        let mut soffice_candidates: Vec<PathBuf> = Vec::new();
        if let Ok(custom) = std::env::var("FC_SOFFICE") {
            soffice_candidates.push(PathBuf::from(custom));
        }
        if let Some(dir) = exe_dir.as_ref() {
            soffice_candidates.push(
                dir.join("bin")
                    .join("libreoffice")
                    .join("program")
                    .join("soffice.exe"),
            );
        }
        soffice_candidates.push(
            manifest_dir
                .join("bin")
                .join("libreoffice")
                .join("program")
                .join("soffice.exe"),
        );
        soffice_candidates.push(PathBuf::from(r"C:\Program Files\LibreOffice\program\soffice.exe"));
        soffice_candidates.push(PathBuf::from(
            r"C:\Program Files (x86)\LibreOffice\program\soffice.exe",
        ));

        let soffice = first_existing(soffice_candidates).or_else(|| which("soffice"));

        let mut pdfium_candidates: Vec<PathBuf> = Vec::new();
        if let Ok(custom) = std::env::var("FC_PDFIUM") {
            pdfium_candidates.push(PathBuf::from(custom));
        }
        if let Some(dir) = resource_dir {
            pdfium_candidates.push(dir.join("resources").join("pdfium.dll"));
            pdfium_candidates.push(dir.join("pdfium.dll"));
        }
        if let Some(dir) = exe_dir.as_ref() {
            pdfium_candidates.push(dir.join("pdfium.dll"));
            pdfium_candidates.push(dir.join("resources").join("pdfium.dll"));
        }
        pdfium_candidates.push(manifest_dir.join("resources").join("pdfium.dll"));

        Self {
            ffmpeg,
            ffprobe,
            soffice,
            pdfium: first_existing(pdfium_candidates),
        }
    }

    pub fn ffmpeg(&self) -> Result<&Path, String> {
        self.ffmpeg
            .as_deref()
            .ok_or_else(|| "未找到 ffmpeg，请把 ffmpeg.exe 放到程序目录的 bin\\ffmpeg 下".to_string())
    }

    pub fn ffprobe(&self) -> Option<&Path> {
        self.ffprobe.as_deref()
    }

    pub fn soffice(&self) -> Option<&Path> {
        self.soffice.as_deref()
    }

    pub fn has_pdf(&self) -> bool {
        self.pdfium.is_some()
    }
}
