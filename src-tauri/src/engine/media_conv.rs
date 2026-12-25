//! 音视频转换：ffmpeg 参数编排、GIF 调色板优化、进度解析、取消支持

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;

use once_cell::sync::Lazy;
use regex::Regex;
use serde_json::Value;

use super::binaries::Binaries;
use super::process::run_streaming;

pub const AUDIO_IN: &[&str] = &[
    "aac", "flac", "m4a", "mp3", "ogg", "opus", "wav", "wma", "ape", "aiff",
];
pub const VIDEO_IN: &[&str] = &[
    "avi", "flv", "m4v", "mkv", "mov", "mp4", "webm", "wmv", "mpg", "mpeg", "ts", "mts", "m2ts",
];
pub const AUDIO_OUT: &[&str] = &["mp3", "wav", "flac", "m4a", "ogg", "aac", "opus", "wma"];
pub const VIDEO_OUT: &[&str] = &["mp4", "webm", "mkv", "mov", "avi", "gif"];
pub const COMPRESS_VIDEO_OUT: &[&str] = &["mp4", "mkv", "webm", "mov"];
pub const COMPRESS_AUDIO_OUT: &[&str] = &["mp3", "m4a", "aac", "ogg", "opus"];

static TIME_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"time=(\d+):(\d+):(\d+\.\d+)").expect("合法的时间正则"));

#[derive(Debug, Clone, Default)]
pub struct MediaInfo {
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub has_video: bool,
    pub has_audio: bool,
}

fn parse_rate(rate: &str) -> f64 {
    if let Some((num, den)) = rate.split_once('/') {
        let num: f64 = num.parse().unwrap_or(0.0);
        let den: f64 = den.parse().unwrap_or(0.0);
        if den > 0.0 {
            return num / den;
        }
    }
    rate.parse().unwrap_or(0.0)
}

pub fn probe(path: &str, bins: &Binaries) -> MediaInfo {
    let mut info = MediaInfo::default();
    let Some(ffprobe) = bins.ffprobe() else {
        return info;
    };
    let args = vec![
        "-v".into(),
        "error".into(),
        "-show_streams".into(),
        "-show_format".into(),
        "-of".into(),
        "json".into(),
        path.to_string(),
    ];
    let Ok((ok, output)) = super::process::run_capture(ffprobe, &args, 30) else {
        return info;
    };
    if !ok {
        return info;
    }
    let Ok(json) = serde_json::from_str::<Value>(&output) else {
        return info;
    };
    if let Some(streams) = json.get("streams").and_then(|s| s.as_array()) {
        for stream in streams {
            match stream.get("codec_type").and_then(|t| t.as_str()) {
                Some("video") => {
                    info.has_video = true;
                    info.width = stream
                        .get("width")
                        .and_then(|w| w.as_u64())
                        .unwrap_or(0) as u32;
                    info.height = stream
                        .get("height")
                        .and_then(|h| h.as_u64())
                        .unwrap_or(0) as u32;
                    info.fps = parse_rate(
                        stream
                            .get("r_frame_rate")
                            .and_then(|r| r.as_str())
                            .unwrap_or("0"),
                    );
                }
                Some("audio") => info.has_audio = true,
                _ => {}
            }
        }
    }
    info.duration = json
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
        .unwrap_or(0.0);
    info
}

pub fn outputs(ext: &str) -> Vec<&'static str> {
    if AUDIO_IN.contains(&ext) {
        AUDIO_OUT.to_vec()
    } else if VIDEO_IN.contains(&ext) {
        let mut all = AUDIO_OUT.to_vec();
        all.extend(VIDEO_OUT.iter().copied());
        all
    } else {
        vec![]
    }
}

pub fn compress_outputs(ext: &str) -> Vec<&'static str> {
    if AUDIO_IN.contains(&ext) {
        COMPRESS_AUDIO_OUT.to_vec()
    } else if VIDEO_IN.contains(&ext) {
        COMPRESS_VIDEO_OUT.to_vec()
    } else {
        vec![]
    }
}

fn no_window_temp(ext: &str) -> PathBuf {
    std::env::temp_dir().join(format!(
        "fc_media_{}_{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        ext
    ))
}

/// 执行 ffmpeg 并把 time= 解析成进度；失败时带回最后几行日志
pub fn run_ffmpeg(
    args: &[String],
    duration: f64,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
    start: u32,
    end: u32,
) -> Result<(), String> {
    let ffmpeg = bins.ffmpeg()?;
    let span = end.saturating_sub(start);
    let outcome = run_streaming(ffmpeg, args, cancel, |line| {
        if duration <= 0.0 {
            return;
        }
        if let Some(caps) = TIME_RE.captures(line) {
            let hours: f64 = caps[1].parse().unwrap_or(0.0);
            let minutes: f64 = caps[2].parse().unwrap_or(0.0);
            let seconds: f64 = caps[3].parse().unwrap_or(0.0);
            let current = hours * 3600.0 + minutes * 60.0 + seconds;
            let ratio = (current / duration).clamp(0.0, 1.0);
            let percent = start + (ratio * span as f64) as u32;
            progress(
                percent.min(end),
                &format!("转换中... {:.0}s / {:.0}s", current, duration),
            );
        }
    })?;
    if !outcome.ok {
        return Err(if outcome.tail.is_empty() {
            "FFmpeg 转换失败".to_string()
        } else {
            format!("FFmpeg 转换失败：{}", outcome.tail)
        });
    }
    Ok(())
}

fn get_duration(input: &str, bins: &Binaries) -> f64 {
    probe(input, bins).duration
}

fn to_gif(
    input: &str,
    output: &Path,
    bins: &Binaries,
    duration: f64,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ffmpeg = bins.ffmpeg()?;
    let palette = no_window_temp("png");
    progress(10, "正在生成调色板...");
    let palette_args = vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string(),
        "-vf".into(),
        "fps=12,scale=480:-1:flags=lanczos,palettegen=stats_mode=diff".into(),
        palette.to_string_lossy().to_string(),
    ];
    let generated = run_streaming(ffmpeg, &palette_args, cancel, |_| {});
    match generated {
        Ok(outcome) if outcome.ok && palette.exists() => {}
        Ok(outcome) => {
            let _ = std::fs::remove_file(&palette);
            return Err(format!("GIF 生成失败（调色板阶段）：{}", outcome.tail));
        }
        Err(e) => {
            let _ = std::fs::remove_file(&palette);
            return Err(e);
        }
    }

    progress(40, "正在生成 GIF（调色板优化）...");
    let gif_args = vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string(),
        "-i".into(),
        palette.to_string_lossy().to_string(),
        "-lavfi".into(),
        "fps=12,scale=480:-1:flags=lanczos[x];[x][1:v]paletteuse=dither=bayer:bayer_scale=5:diff_mode=rectangle".into(),
        "-loop".into(),
        "0".into(),
        output.to_string_lossy().to_string(),
    ];
    let result = run_ffmpeg(&gif_args, duration, bins, cancel, progress, 40, 95);
    let _ = std::fs::remove_file(&palette);
    result?;
    progress(100, "GIF 转换完成");
    Ok("GIF 转换成功（调色板优化）".into())
}

fn codec_args(format: &str, is_video: bool) -> Vec<String> {
    let args: Vec<&str> = match format {
        "mp3" => vec!["-codec:a", "libmp3lame", "-q:a", "2"],
        "aac" => vec!["-codec:a", "aac", "-b:a", "192k"],
        "opus" => vec!["-codec:a", "libopus", "-b:a", "128k"],
        "flac" => vec!["-codec:a", "flac"],
        "wav" => vec!["-codec:a", "pcm_s16le"],
        "m4a" => vec!["-codec:a", "aac", "-b:a", "192k"],
        "ogg" => vec!["-codec:a", "libvorbis", "-q:a", "5"],
        "wma" => vec!["-codec:a", "wmav2", "-b:a", "192k"],
        "mp4" => vec![
            "-codec:v", "libx264", "-preset", "medium", "-crf", "23", "-codec:a", "aac", "-b:a",
            "192k", "-movflags", "+faststart",
        ],
        "webm" => vec![
            "-codec:v",
            "libvpx-vp9",
            "-crf",
            "30",
            "-b:v",
            "0",
            "-codec:a",
            "libopus",
        ],
        "mkv" => vec!["-codec", "copy"],
        "mov" => vec!["-codec:v", "libx264", "-codec:a", "aac"],
        "avi" => vec!["-codec:v", "mpeg4", "-q:v", "3", "-codec:a", "mp3"],
        _ => vec![],
    };
    let mut args: Vec<String> = args.into_iter().map(|s| s.to_string()).collect();
    // 视频转音频时丢画面，避免产出「只有音频流的 mp4」
    if is_video && AUDIO_OUT.contains(&format) {
        args.push("-vn".into());
    }
    args
}

pub fn convert(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ext = super::formats::extension(input);
    let info = probe(input, bins);
    let is_video = VIDEO_IN.contains(&ext.as_str())
        || (info.has_video && !AUDIO_IN.contains(&ext.as_str()));

    if is_video && AUDIO_OUT.contains(&format) && !info.has_audio {
        return Err("此视频不包含音频流，无法提取音频".into());
    }
    if format == "gif" && !is_video {
        return Err("GIF 只能由视频文件生成，当前输入不含视频流".into());
    }

    let duration = if info.duration > 0.0 {
        info.duration
    } else {
        get_duration(input, bins)
    };
    progress(5, "开始转换...");

    if format == "gif" {
        return to_gif(input, output, bins, duration, cancel, progress);
    }

    let mut args: Vec<String> = vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string(),
    ];
    args.extend(codec_args(format, is_video));
    args.push(output.to_string_lossy().to_string());

    match run_ffmpeg(&args, duration, bins, cancel, progress, 5, 95) {
        Ok(()) => {
            progress(100, "转换完成");
            Ok("音视频转换成功".into())
        }
        Err(error) => {
            // 用 -codec copy 封装 mkv 时，源编码可能与容器不兼容，回退重编码
            if format == "mkv" && !error.contains("已取消") {
                progress(50, "正在自动重编码...");
                let fallback: Vec<String> = vec![
                    "-y".into(),
                    "-v".into(),
                    "error".into(),
                    "-i".into(),
                    input.to_string(),
                    "-codec:v".into(),
                    "libx264".into(),
                    "-codec:a".into(),
                    "aac".into(),
                    output.to_string_lossy().to_string(),
                ];
                run_ffmpeg(&fallback, duration, bins, cancel, progress, 50, 95)?;
                progress(100, "转换完成");
                return Ok("音视频转换成功（已自动重编码）".into());
            }
            Err(error)
        }
    }
}
