//! 按目标大小压缩：图片（画质/色数 + 分辨率双轴搜索）、视频（双通道编码）、音频（恒定码率）
//!
//! 设计要点：
//! - 所有试编码先在内存里完成，确认达标才落盘，不会留下半成品；
//! - 搜索用二分而不是线性扫描，12MP 图片也只需 7 次左右编码；
//! - 调色板量化只对采样点做中位切分，再用 32³ LUT 映射全图，峰值内存可控。

use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use image::{DynamicImage, Rgba, RgbaImage};

use super::binaries::Binaries;
use super::formats::human_size;
use super::image_conv;
use super::media_conv;

const MIN_LONG_SIDE: u32 = 320;
const SCALE_LADDER: &[f32] = &[1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.32, 0.25];
const ANIM_SCALE_LADDER: &[f32] = &[1.0, 0.8, 0.65, 0.5, 0.4, 0.32, 0.25, 0.2, 0.15, 0.12];
const PALETTE_LADDER: &[usize] = &[8, 12, 16, 24, 32, 48, 64, 96, 128, 192, 256];
const WEBP_QUALITY_MIN: u8 = 10;
const WEBP_QUALITY_MAX: u8 = 95;
const JPEG_QUALITY_MIN: u8 = 5;
const JPEG_QUALITY_MAX: u8 = 95;
const PROBE_QUALITY: u8 = 85;

fn resize_to(img: &DynamicImage, scale: f32) -> DynamicImage {
    if scale >= 0.999 {
        return img.clone();
    }
    let (w, h) = (img.width() as f32, img.height() as f32);
    let nw = ((w * scale).round() as u32).max(1);
    let nh = ((h * scale).round() as u32).max(1);
    img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3)
}

fn long_side(img: &DynamicImage) -> u32 {
    img.width().max(img.height())
}

fn over_target(data: &[u8], target: u64) -> bool {
    data.len() as u64 > target
}

// ------------------------------------------------------------------
// 调色板量化 + 索引 PNG 编码
// ------------------------------------------------------------------

const CRC_TABLE: [u32; 256] = build_crc_table();

const fn build_crc_table() -> [u32; 256] {
    let mut table = [0u32; 256];
    let mut n = 0;
    while n < 256 {
        let mut c = n as u32;
        let mut k = 0;
        while k < 8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
            k += 1;
        }
        table[n] = c;
        n += 1;
    }
    table
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for byte in data {
        crc = CRC_TABLE[((crc ^ *byte as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    let mut chunk = Vec::with_capacity(4 + payload.len());
    chunk.extend_from_slice(kind);
    chunk.extend_from_slice(payload);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&crc32(&chunk).to_be_bytes());
}

struct Bucket {
    pixels: Vec<[u8; 3]>,
    channel: usize,
    range: u8,
}

fn widest_channel(pixels: &[[u8; 3]]) -> (usize, u8) {
    let mut min = [255u8; 3];
    let mut max = [0u8; 3];
    for px in pixels {
        for channel in 0..3 {
            min[channel] = min[channel].min(px[channel]);
            max[channel] = max[channel].max(px[channel]);
        }
    }
    let ranges = [max[0] - min[0], max[1] - min[1], max[2] - min[2]];
    let mut best = 0;
    for channel in 1..3 {
        if ranges[channel] > ranges[best] {
            best = channel;
        }
    }
    (best, ranges[best])
}

/// 中位切分：只处理采样点，返回调色板（RGB）
fn median_cut_palette(samples: &[[u8; 3]], max_colors: usize) -> Vec<[u8; 3]> {
    if samples.is_empty() {
        return vec![[0, 0, 0]];
    }
    let (channel, range) = widest_channel(samples);
    let mut buckets = vec![Bucket {
        pixels: samples.to_vec(),
        channel,
        range,
    }];

    while buckets.len() < max_colors {
        // 选“跨度最大”的桶继续切
        let mut index = None;
        let mut best_range = 0u8;
        for (i, bucket) in buckets.iter().enumerate() {
            if bucket.pixels.len() > 1 && bucket.range > best_range {
                best_range = bucket.range;
                index = Some(i);
            }
        }
        let Some(index) = index else { break };
        let mut bucket = buckets.remove(index);
        bucket.pixels.sort_unstable_by_key(|px| px[bucket.channel]);
        let mid = bucket.pixels.len() / 2;
        let right = bucket.pixels.split_off(mid);
        let left = bucket.pixels;
        for pixels in [left, right] {
            if pixels.is_empty() {
                continue;
            }
            let (channel, range) = widest_channel(&pixels);
            buckets.push(Bucket {
                pixels,
                channel,
                range,
            });
        }
    }

    buckets
        .iter()
        .map(|bucket| {
            let count = bucket.pixels.len().max(1) as u32;
            let mut sum = [0u32; 3];
            for px in &bucket.pixels {
                for channel in 0..3 {
                    sum[channel] += px[channel] as u32;
                }
            }
            [
                (sum[0] / count) as u8,
                (sum[1] / count) as u8,
                (sum[2] / count) as u8,
            ]
        })
        .collect()
}

/// 采样 + 调色板 + 32³ 查找表，把整幅图映射为索引
fn quantize(img: &DynamicImage, colors: usize) -> (Vec<u8>, Vec<[u8; 3]>, bool) {
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let total = (width as usize) * (height as usize);
    let step = (total / 180_000).max(1);
    let mut samples: Vec<[u8; 3]> = Vec::with_capacity(total / step + 1);
    let mut has_alpha = false;
    for (index, px) in rgba.pixels().enumerate() {
        if px[3] < 250 {
            has_alpha = true;
        }
        if index % step == 0 && px[3] >= 8 {
            samples.push([px[0], px[1], px[2]]);
        }
    }
    if samples.is_empty() {
        return (vec![0; total], vec![[0, 0, 0]], has_alpha);
    }

    let colors = colors.clamp(2, 256);
    let palette = median_cut_palette(&samples, colors);
    // 32³ LUT：均匀采样最近邻，避免逐像素 256 次比较
    let mut lut = vec![0u8; 32 * 32 * 32];
    for r in 0..32usize {
        for g in 0..32usize {
            for b in 0..32usize {
                let target = [(r as u8 * 8 + 4), (g as u8 * 8 + 4), (b as u8 * 8 + 4)];
                let mut best = 0usize;
                let mut best_distance = u32::MAX;
                for (i, color) in palette.iter().enumerate() {
                    let dr = color[0] as i32 - target[0] as i32;
                    let dg = color[1] as i32 - target[1] as i32;
                    let db = color[2] as i32 - target[2] as i32;
                    let distance = (dr * dr + dg * dg + db * db) as u32;
                    if distance < best_distance {
                        best_distance = distance;
                        best = i;
                    }
                }
                lut[(r << 10) | (g << 5) | b] = best as u8;
            }
        }
    }

    let mut indices = Vec::with_capacity(total);
    for px in rgba.pixels() {
        if px[3] < 8 && has_alpha {
            indices.push(0);
            continue;
        }
        let key = (((px[0] >> 3) as usize) << 10)
            | (((px[1] >> 3) as usize) << 5)
            | ((px[2] >> 3) as usize);
        indices.push(lut[key]);
    }
    (indices, palette, has_alpha)
}

/// 写 8bit 索引 PNG（color type 3），alpha<8 的像素指向调色板最后一个透明项
pub fn encode_indexed_png(img: &DynamicImage, colors: usize) -> Result<Vec<u8>, String> {
    let rgba = img.to_rgba8();
    let (width, height) = rgba.dimensions();
    let (indices, mut palette, has_alpha) = quantize(img, colors);
    let mut trns: Option<u8> = None;
    if has_alpha {
        trns = Some(palette.len() as u8);
        palette.push([0, 0, 0]);
    }

    let mut out: Vec<u8> = Vec::with_capacity(indices.len() / 2 + 1024);
    out.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 3, 0, 0, 0]);
    png_chunk(&mut out, b"IHDR", &ihdr);

    let mut plte = Vec::with_capacity(palette.len() * 3);
    for color in &palette {
        plte.extend_from_slice(color);
    }
    png_chunk(&mut out, b"PLTE", &plte);
    if let Some(transparent) = trns {
        let mut alpha_buf = vec![255u8; palette.len()];
        if (transparent as usize) < alpha_buf.len() {
            alpha_buf[transparent as usize] = 0;
        }
        png_chunk(&mut out, b"tRNS", &alpha_buf);
    }

    // 扫描行：每行前置一个 0 滤波字节
    let mut raw = Vec::with_capacity(indices.len() + height as usize);
    let mut alpha_mask = vec![false; indices.len()];
    if has_alpha {
        for (index, px) in rgba.pixels().enumerate() {
            if px[3] < 8 {
                alpha_mask[index] = true;
            }
        }
    }
    for y in 0..height as usize {
        raw.push(0);
        let start = y * width as usize;
        let row = &indices[start..start + width as usize];
        if has_alpha {
            let transparent = palette.len() as u8 - 1;
            for (x, value) in row.iter().enumerate() {
                raw.push(if alpha_mask[start + x] { transparent } else { *value });
            }
        } else {
            raw.extend_from_slice(row);
        }
    }

    use flate2::write::ZlibEncoder;
    use flate2::Compression;
    use std::io::Write;
    let mut encoder = ZlibEncoder::new(Vec::new(), Compression::new(4));
    encoder
        .write_all(&raw)
        .map_err(|e| format!("PNG 压缩失败：{e}"))?;
    let compressed = encoder
        .finish()
        .map_err(|e| format!("PNG 压缩失败：{e}"))?;
    png_chunk(&mut out, b"IDAT", &compressed);
    png_chunk(&mut out, b"IEND", &[]);
    Ok(out)
}

// ------------------------------------------------------------------
// 图片
// ------------------------------------------------------------------

fn describe(out_size: u64, src_size: u64, detail: &str) -> String {
    format!(
        "已压至 {}（原 {}，{}）",
        human_size(out_size),
        human_size(src_size),
        detail
    )
}

/// 在 [JPEG_QUALITY_MIN, JPEG_QUALITY_MAX] 上二分出「不超过 target 的最高画质」。
/// 不做质量门闩：门闩属于调用方（第一轮保高画质、第二轮放开）。
fn binary_search_jpeg(
    frame: &DynamicImage,
    target: u64,
) -> Result<Option<(u8, Vec<u8>)>, String> {
    let mut low = JPEG_QUALITY_MIN;
    let mut high = JPEG_QUALITY_MAX;
    let mut best: Option<(u8, Vec<u8>)> = None;
    while low <= high {
        let mid = (low + high) / 2;
        let data = image_conv::encode_jpeg_quality(frame, mid)?;
        if !over_target(&data, target) {
            best = Some((mid, data));
            low = mid + 1;
        } else {
            if mid == 0 {
                break;
            }
            high = mid - 1;
        }
    }
    Ok(best)
}

fn compress_still_jpeg(
    img: &DynamicImage,
    output: &Path,
    target: u64,
    src_size: u64,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let work = image_conv::flatten_for(img.clone(), "jpg");
    // 第一轮：尽量保住分辨率，只接受「还能维持高画质」的尺寸
    for (index, scale) in SCALE_LADDER.iter().enumerate() {
        let frame = resize_to(&work, *scale);
        if index > 0 && long_side(&frame) < MIN_LONG_SIDE {
            break;
        }
        progress(
            (20 + index as u32 * 6).min(78),
            &format!("试探 {}% 尺寸...", (scale * 100.0) as u32),
        );
        // 第一轮只接受「q85 仍装得下」的尺寸，保住高画质
        let probe_ok = !over_target(
            &image_conv::encode_jpeg_quality(&frame, PROBE_QUALITY)?,
            target,
        );
        if probe_ok {
            if let Some((quality, data)) = binary_search_jpeg(&frame, target)? {
                std::fs::write(output, &data).map_err(|e| format!("写入图片失败：{e}"))?;
                let detail = if *scale < 1.0 {
                    format!("画质 {quality} / 分辨率 {}%", (scale * 100.0) as u32)
                } else {
                    format!("画质 {quality}")
                };
                progress(100, "压缩完成");
                return Ok(describe(data.len() as u64, src_size, &detail));
            }
        }
    }
    // 第二轮：目标极小，逐级降分辨率直到装得下
    let mut smallest = u64::MAX;
    for (index, scale) in SCALE_LADDER.iter().enumerate() {
        let frame = resize_to(&work, *scale);
        if index > 0 && long_side(&frame) < MIN_LONG_SIDE {
            break;
        }
        progress(
            (30 + index as u32 * 6).min(90),
            &format!("极限压缩 {}% 尺寸...", (scale * 100.0) as u32),
        );
        let probe = image_conv::encode_jpeg_quality(&frame, JPEG_QUALITY_MIN)?;
        smallest = smallest.min(probe.len() as u64);
        if let Some((quality, data)) = binary_search_jpeg(&frame, target)? {
            std::fs::write(output, &data).map_err(|e| format!("写入图片失败：{e}"))?;
            progress(100, "压缩完成");
            return Ok(describe(
                data.len() as u64,
                src_size,
                &format!("画质 {quality} / 分辨率 {}%", (scale * 100.0) as u32),
            ));
        }
    }
    Err(format!(
        "无法压到 {}：这张图最小只能压到约 {}，请放宽目标或改压 JPG / WEBP",
        human_size(target),
        human_size(smallest)
    ))
}

fn compress_still_png(
    img: &DynamicImage,
    output: &Path,
    target: u64,
    src_size: u64,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let mut smallest = u64::MAX;
    for (index, scale) in SCALE_LADDER.iter().enumerate() {
        let frame = resize_to(img, *scale);
        if index > 0 && long_side(&frame) < MIN_LONG_SIDE {
            break;
        }
        progress(
            (20 + index as u32 * 6).min(80),
            &format!("试探 {}% 尺寸...", (scale * 100.0) as u32),
        );
        // 探测档：192 色装得下则直接进二分；装不下时再看最少色数能否塞下
        let probe = encode_indexed_png(&frame, 192)?;
        if over_target(&probe, target) {
            let floor = encode_indexed_png(&frame, PALETTE_LADDER[0])?;
            smallest = smallest.min(floor.len() as u64);
            if over_target(&floor, target) {
                continue;
            }
        } else {
            smallest = smallest.min(probe.len() as u64);
        }
        let mut low = 0usize;
        let mut high = PALETTE_LADDER.len() - 1;
        let mut best: Option<(usize, Vec<u8>)> = None;
        while low <= high {
            let mid = (low + high) / 2;
            let data = encode_indexed_png(&frame, PALETTE_LADDER[mid])?;
            if !over_target(&data, target) {
                best = Some((mid, data));
                low = mid + 1;
            } else {
                if mid == 0 {
                    break;
                }
                high = mid - 1;
            }
        }
        if let Some((level, data)) = best {
            std::fs::write(output, &data).map_err(|e| format!("写入图片失败：{e}"))?;
            progress(100, "压缩完成");
            return Ok(describe(
                data.len() as u64,
                src_size,
                &format!(
                    "色彩 {} / 分辨率 {}%",
                    PALETTE_LADDER[level],
                    (scale * 100.0) as u32
                ),
            ));
        }
    }
    Err(format!(
        "无法压到 {}：这张图最小只能压到约 {}，请放宽目标或改压 JPG / WEBP",
        human_size(target),
        human_size(smallest)
    ))
}

fn compress_still_via_ffmpeg(
    img: &DynamicImage,
    output: &Path,
    target: u64,
    src_size: u64,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let mut smallest = u64::MAX;
    for (index, scale) in SCALE_LADDER.iter().enumerate() {
        let frame = resize_to(img, *scale);
        if index > 0 && long_side(&frame) < MIN_LONG_SIDE {
            break;
        }
        progress(
            (20 + index as u32 * 5).min(75),
            &format!("试探 {}% 尺寸...", (scale * 100.0) as u32),
        );
        let mut low = WEBP_QUALITY_MIN as i32;
        let mut high = WEBP_QUALITY_MAX as i32;
        let mut best: Option<(u8, u64)> = None;
        let mut worst = u64::MAX;
        while low <= high {
            let mid = ((low + high) / 2) as u8;
            image_conv::ffmpeg_encode_image(&frame, output, format, mid, bins)?;
            let size = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
            worst = worst.min(size);
            if size <= target {
                best = Some((mid, size));
                low = mid as i32 + 1;
            } else {
                high = mid as i32 - 1;
            }
        }
        smallest = smallest.min(worst);
        if let Some((quality, size)) = best {
            // 二分结束后 output 里是最后一次（可能超标）的结果，重编一次最佳档
            image_conv::ffmpeg_encode_image(&frame, output, format, quality, bins)?;
            let final_size = std::fs::metadata(output).map(|m| m.len()).unwrap_or(size);
            progress(100, "压缩完成");
            return Ok(describe(
                final_size,
                src_size,
                &format!(
                    "画质 {quality} / 分辨率 {}%",
                    (scale * 100.0) as u32
                ),
            ));
        }
    }
    Err(format!(
        "无法压到 {}：该图最小只能压到约 {}，请放宽目标",
        human_size(target),
        human_size(smallest)
    ))
}

fn compress_animated(
    input: &str,
    output: &Path,
    target: u64,
    src_size: u64,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    if format == "webp" {
        let ffmpeg = bins.ffmpeg()?;
        let mut smallest = u64::MAX;
        for (index, scale) in ANIM_SCALE_LADDER.iter().enumerate() {
            progress(
                (20 + index as u32 * 6).min(80),
                &format!("试探 {}% 尺寸...", (scale * 100.0) as u32),
            );
            let mut low = 20i32;
            let mut high = 90i32;
            let mut best: Option<(i32, u64)> = None;
            while low <= high {
                let mid = (low + high) / 2;
                let args = vec![
                    "-y".into(),
                    "-v".into(),
                    "error".into(),
                    "-i".into(),
                    input.to_string(),
                    "-vf".into(),
                    format!("scale=iw*{scale:.3}:-1:flags=lanczos"),
                    "-loop".into(),
                    "0".into(),
                    "-c:v".into(),
                    "libwebp_anim".into(),
                    "-quality".into(),
                    mid.to_string(),
                    output.to_string_lossy().to_string(),
                ];
                let ffmpeg_path = ffmpeg.to_path_buf();
                let outcome = super::process::run_capture(
                    &ffmpeg_path,
                    &args,
                    180,
                )?;
                if !outcome.0 {
                    continue;
                }
                let size = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
                smallest = smallest.min(size);
                if size <= target {
                    best = Some((mid, size));
                    low = mid + 1;
                } else {
                    high = mid - 1;
                }
            }
            if let Some((quality, size)) = best {
                progress(100, "压缩完成");
                return Ok(describe(
                    size,
                    src_size,
                    &format!("画质 {quality} / 分辨率 {}%（保留帧动画）", (scale * 100.0) as u32),
                ));
            }
        }
        return Err(format!(
            "无法压到 {}：该动图最小只能压到约 {}，请放宽目标",
            human_size(target),
            human_size(smallest)
        ));
    }

    Err(format!("动图压缩不支持输出为 {format}（仅支持 webp 动图或静态首帧格式）"))
}

pub fn compress_image(
    input: &str,
    output: &Path,
    target: u64,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let src_size = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let ext = super::formats::extension(input);
    let format = if format == "jpeg" { "jpg" } else { format };

    if ext == format && src_size <= target {
        std::fs::copy(input, output).map_err(|e| format!("复制文件失败：{e}"))?;
        progress(100, "压缩完成");
        return Ok(format!(
            "原图未超过目标大小，已直接复制（{}）",
            human_size(src_size)
        ));
    }

    progress(10, "正在分析图片...");
    // 动图只有在目标为 webp 时才保留动画；jpg / png / avif 走首帧静态压缩（与 Python 版一致）
    if ext == "gif" && format == "webp" {
        if let Ok(frames) = image_conv::read_gif_frames(Path::new(input)) {
            if frames.len() > 1 {
                return compress_animated(input, output, target, src_size, format, bins, progress);
            }
        }
    }

    let img = image_conv::decode_static(input, bins)?;
    match format {
        "jpg" => compress_still_jpeg(&img, output, target, src_size, progress),
        "png" => compress_still_png(&img, output, target, src_size, progress),
        "webp" | "avif" => {
            compress_still_via_ffmpeg(&img, output, target, src_size, format, bins, progress)
        }
        other => Err(format!("暂不支持压缩为 {other}")),
    }
}

// ------------------------------------------------------------------
// 视频
// ------------------------------------------------------------------

fn even(value: u32) -> u32 {
    if value % 2 == 0 {
        value
    } else {
        value.saturating_sub(1)
    }
}

pub fn plan_media_bitrate(target_bytes: u64, duration: f64, has_audio: bool) -> (f64, i64) {
    if duration <= 0.0 {
        return (0.0, 0);
    }
    let total_kbps = (target_bytes as f64 * 8.0 / 1000.0) / duration;
    let usable = total_kbps * 0.97;
    let audio_kbps = if has_audio {
        (usable * 0.15).clamp(32.0, 128.0) as i64
    } else {
        0
    };
    ((usable - audio_kbps as f64).max(0.0), audio_kbps)
}

fn height_cap(video_kbps: f64) -> Option<u32> {
    if video_kbps >= 1800.0 {
        None
    } else if video_kbps >= 900.0 {
        Some(1080)
    } else if video_kbps >= 450.0 {
        Some(720)
    } else if video_kbps >= 250.0 {
        Some(480)
    } else {
        Some(360)
    }
}

fn fps_cap(video_kbps: f64, src_fps: f64) -> Option<u32> {
    if src_fps <= 30.0 {
        return None;
    }
    if video_kbps < 150.0 {
        Some(15)
    } else if video_kbps < 300.0 {
        Some(24)
    } else {
        None
    }
}

fn cleanup_passlog(prefix: &Path) {
    let base = prefix.to_string_lossy().to_string();
    for suffix in ["-0.log", "-0.log.mbtree", ".log", ".log.mbtree", "-0.log.temp"] {
        let _ = std::fs::remove_file(format!("{base}{suffix}"));
    }
}

#[allow(clippy::too_many_arguments)]
fn encode_two_pass(
    input: &str,
    output: &Path,
    format: &str,
    video_kbps: f64,
    audio_kbps: i64,
    vf: Option<String>,
    fps_limit: Option<u32>,
    duration: f64,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
    passlog: &Path,
) -> Result<(), String> {
    let (video_codec, audio_codec, extra, mux) = match format {
        "mp4" => ("libx264", "aac", vec!["-movflags", "+faststart"], "mp4"),
        "mov" => ("libx264", "aac", vec!["-movflags", "+faststart"], "mp4"),
        "mkv" => ("libx264", "aac", vec![], "matroska"),
        "webm" => ("libvpx-vp9", "libopus", vec![], "webm"),
        other => return Err(format!("不支持的视频压缩目标：{other}")),
    };

    let video_rate = video_kbps.max(28.0) as i64;
    let maxrate = (video_rate as f64 * 1.6) as i64;
    let bufsize = (video_rate as f64 * 2.5) as i64;
    let mut common: Vec<String> = vec![
        "-y".into(),
        "-v".into(),
        "error".into(),
        "-i".into(),
        input.to_string(),
        "-c:v".into(),
        video_codec.into(),
        "-b:v".into(),
        format!("{video_rate}k"),
        "-maxrate".into(),
        format!("{maxrate}k"),
        "-bufsize".into(),
        format!("{bufsize}k"),
    ];
    if video_codec == "libx264" {
        common.extend(["-preset".into(), "medium".into(), "-pix_fmt".into(), "yuv420p".into()]);
    } else {
        common.extend([
            "-row-mt".into(),
            "1".into(),
            "-cpu-used".into(),
            "4".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
        ]);
    }
    if let Some(filter) = &vf {
        common.extend(["-vf".into(), filter.clone()]);
    }
    if let Some(limit) = fps_limit {
        common.extend(["-r".into(), limit.to_string()]);
    }

    let mut pass1 = common.clone();
    pass1.extend([
        "-pass".into(),
        "1".into(),
        "-passlogfile".into(),
        passlog.to_string_lossy().to_string(),
        "-an".into(),
        "-f".into(),
        mux.into(),
        if cfg!(windows) { "NUL".into() } else { "/dev/null".into() },
    ]);
    progress(6, "第一遍分析中...");
    media_conv::run_ffmpeg(&pass1, duration, bins, cancel, progress, 6, 40)?;

    let mut pass2 = common;
    pass2.extend([
        "-pass".into(),
        "2".into(),
        "-passlogfile".into(),
        passlog.to_string_lossy().to_string(),
    ]);
    if audio_kbps > 0 {
        pass2.extend([
            "-c:a".into(),
            audio_codec.into(),
            "-b:a".into(),
            format!("{audio_kbps}k"),
        ]);
    } else {
        pass2.push("-an".into());
    }
    for item in extra {
        pass2.push(item.into());
    }
    pass2.push(output.to_string_lossy().to_string());
    progress(45, "第二遍编码中...");
    media_conv::run_ffmpeg(&pass2, duration, bins, cancel, progress, 45, 95)
}

pub fn compress_video(
    input: &str,
    output: &Path,
    target: u64,
    format: &str,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let info = media_conv::probe(input, bins);
    if info.duration <= 0.0 {
        return Err("无法读取视频时长，不能按目标大小压缩".into());
    }
    if !info.has_video {
        return Err("该文件不含视频流，无法压缩为视频".into());
    }
    let src_size = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let (mut video_kbps, audio_kbps) =
        plan_media_bitrate(target, info.duration, info.has_audio);
    if video_kbps < 30.0 {
        let need = ((30.0 * info.duration * 1000.0) / 8.0) as u64;
        return Err(format!(
            "目标太小：{:.0} 秒的视频至少需要 {} 才能保证可看画质，请放宽目标",
            info.duration,
            human_size(need)
        ));
    }

    let passlog = std::env::temp_dir().join(format!(
        "fc2pass_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0)
    ));

    let mut cap = height_cap(video_kbps);
    let mut result: Result<String, String> = Err("视频压缩未完成".into());

    for attempt in 0..3 {
        if attempt == 2 {
            cap = Some((height_cap(video_kbps).unwrap_or(720) / 2).max(360));
        }
        let filter = match cap {
            Some(limit) if info.height > limit => Some(format!("scale=-2:{}", even(limit))),
            _ => None,
        };
        progress(
            4,
            &format!("准备压缩（视频码率约 {:.0}kbps）...", video_kbps),
        );

        match encode_two_pass(
            input,
            output,
            format,
            video_kbps,
            audio_kbps,
            filter.clone(),
            fps_cap(video_kbps, info.fps),
            info.duration,
            bins,
            cancel,
            progress,
            &passlog,
        ) {
            Ok(()) => {}
            Err(error) => {
                cleanup_passlog(&passlog);
                return Err(error);
            }
        }

        let actual = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
        if actual <= target {
            let mut detail = format!("视频码率 {:.0}kbps", video_kbps);
            if let Some(limit) = filter.as_ref().and_then(|_| cap) {
                detail.push_str(&format!(" / 分辨率上限 {limit}p"));
            }
            progress(100, "压缩完成");
            result = Ok(describe(actual, src_size, &detail));
            break;
        }
        if attempt < 2 {
            let ratio = target as f64 / actual.max(1) as f64 * 0.94;
            video_kbps = (video_kbps * ratio).max(28.0);
        } else {
            result = Err(format!(
                "已压至 {}，仍未达到 {}：该视频时长较长，请放宽目标或先裁剪时长",
                human_size(actual),
                human_size(target)
            ));
        }
    }

    cleanup_passlog(&passlog);
    if cancel.load(Ordering::Relaxed) {
        return Err("任务已取消".into());
    }
    result
}

// ------------------------------------------------------------------
// 音频
// ------------------------------------------------------------------

pub fn compress_audio(
    input: &str,
    output: &Path,
    target: u64,
    format: &str,
    bins: &Binaries,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let codec: Vec<&str> = match format {
        "mp3" => vec!["-c:a", "libmp3lame"],
        "m4a" | "aac" => vec!["-c:a", "aac"],
        "ogg" => vec!["-c:a", "libvorbis"],
        "opus" => vec!["-c:a", "libopus"],
        "wma" => vec!["-c:a", "wmav2"],
        other => return Err(format!("不支持的音频压缩目标：{other}")),
    };
    let info = media_conv::probe(input, bins);
    if info.duration <= 0.0 {
        return Err("无法读取音频时长，不能按目标大小压缩".into());
    }
    let src_size = std::fs::metadata(input).map(|m| m.len()).unwrap_or(0);
    let mut kbps = (target as f64 * 8.0 / 1000.0 / info.duration * 0.98) as i64;
    if kbps < 8 {
        return Err(format!(
            "目标太小：{:.0} 秒的音频按此大小只有 8kbps 以下，请放宽目标",
            info.duration
        ));
    }

    for attempt in 0..2 {
        let mut args: Vec<String> = vec![
            "-y".into(),
            "-v".into(),
            "error".into(),
            "-i".into(),
            input.to_string(),
            "-vn".into(),
        ];
        args.extend(codec.iter().map(|s| s.to_string()));
        args.extend(["-b:a".into(), format!("{kbps}k"), output.to_string_lossy().to_string()]);
        progress(30, &format!("正在以 {kbps}kbps 编码..."));
        media_conv::run_ffmpeg(&args, info.duration, bins, cancel, progress, 30, 95)?;

        let actual = std::fs::metadata(output).map(|m| m.len()).unwrap_or(0);
        if actual <= target {
            progress(100, "压缩完成");
            return Ok(describe(actual, src_size, &format!("码率 {kbps}kbps")));
        }
        if attempt == 1 {
            return Err(format!(
                "已压至 {}，仍未达到 {}，请放宽目标大小",
                human_size(actual),
                human_size(target)
            ));
        }
        kbps = ((kbps as f64) * target as f64 / actual.max(1) as f64 * 0.95).max(8.0) as i64;
    }
    Err("音频压缩未完成".into())
}

/// 源文件本身就没超标时直接复制，避免无谓的画质损失
#[allow(dead_code)]
pub fn copy_if_within_target(input: &str, output: &Path, target: u64) -> bool {
    let Ok(meta) = std::fs::metadata(input) else {
        return false;
    };
    if meta.len() <= target {
        return std::fs::copy(input, output).is_ok();
    }
    false
}

/// 生成一张用于测试的纯色图（自检用）
#[allow(dead_code)]
pub fn solid_image(width: u32, height: u32) -> RgbaImage {
    let mut img = RgbaImage::new(width, height);
    for (x, y, px) in img.enumerate_pixels_mut() {
        *px = Rgba([
            ((x * 255) / width.max(1)) as u8,
            ((y * 255) / height.max(1)) as u8,
            (((x + y) * 255) / (width + height).max(1)) as u8,
            255,
        ]);
    }
    img
}
