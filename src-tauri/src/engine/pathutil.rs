//! 输出路径处理：自动避让重名、绝不覆盖源文件

use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// 在 `dir` 下为 `stem.ext` 找一个不与源文件冲突、也不与本次任务已用路径冲突的位置
pub fn unique_output(
    dir: &Path,
    stem: &str,
    ext: &str,
    taken: &mut HashSet<String>,
    source: Option<&Path>,
) -> PathBuf {
    let ext = ext.trim_start_matches('.');
    let source_abs = source.map(|p| normalize(p));
    let mut candidate = dir.join(format!("{stem}.{ext}"));
    let mut index = 1;
    loop {
        let key = normalize(&candidate);
        let clashes_source = source_abs.as_deref() == Some(key.as_str());
        if !clashes_source && !taken.contains(&key) && !candidate.exists() {
            taken.insert(key);
            return candidate;
        }
        if !clashes_source && !taken.contains(&key) && candidate.exists() {
            // 已存在同名文件：交给下面继续加序号，保持历史行为
        }
        candidate = dir.join(format!("{stem}({index}).{ext}"));
        index += 1;
        if index > 9999 {
            taken.insert(normalize(&candidate));
            return candidate;
        }
    }
}

/// 目标已存在时追加 (1)(2)…，用于单文件多页输出
pub fn ensure_unique(path: &Path) -> PathBuf {
    if !path.exists() {
        return path.to_path_buf();
    }
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("output");
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let mut i = 1;
    loop {
        let candidate = parent.join(format!("{stem}({i}).{ext}"));
        if !candidate.exists() {
            return candidate;
        }
        i += 1;
        if i > 9999 {
            return path.to_path_buf();
        }
    }
}

pub fn normalize(path: &Path) -> String {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    absolute.to_string_lossy().replace('/', "\\").to_lowercase()
}

/// 统一的成功文案里的路径展示
pub fn display(path: &Path) -> String {
    path.to_string_lossy().to_string()
}
