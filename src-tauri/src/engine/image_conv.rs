//! 图片转换：解码（含 SVG / HEIC / AVIF 兼容）与编码（含 WebP / AVIF / ICO / PDF）

use std::fs::File;
use std::io::BufWriter;
use std::path::{Path, PathBuf};

use image::codecs::gif::{GifEncoder, Repeat};
use image::codecs::jpeg::JpegEncoder;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::imageops::FilterType as ResizeFilter;
use image::{AnimationDecoder, Delay, DynamicImage, ExtendedColorType, Frame, ImageEncoder, ImageFormat, RgbaImage};
use resvg::tiny_skia;
use resvg::usvg;

use super::binaries::Binaries;
use super::process::run_capture;

pub const IMAGE_TARGETS: &[&str] = &[
    "png", "jpg", "jpeg", "webp", "gif", "avif", "tif", "tiff", "bmp", "ico", "pdf",
];

fn temp_path(ext: &str) -> PathBuf {
    let unique = format!(
        "fc_{}_{}.{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
        ext
    );
    std::env::temp_dir().join(unique)
}

/// SVG 栅格化（默认长边 2000px，够印刷预览且不至于爆内存）
fn rasterize_svg(path: &Path) -> Result<DynamicImage, String> {
    let data = std::fs::read(path).map_err(|e| format!("读取 SVG 失败：{e}"))?;
    let options = usvg::Options::default();
    let tree = usvg::Tree::from_data(&data, &options, &usvg::Resolvers::default())
        .map_err(|e| format!("解析 SVG 失败：{e}"))?;
    let size = tree.size();
    let (w, h) = (size.width(), size.height());
    if !(w > 0.0 && h > 0.0) {
        return Err("SVG 没有可渲染内容".into());
    }
    let scale = (2000.0 / w.max(h)).min(4.0).max(0.2);
    let pw = ((w * scale).round() as u32).max(1);
    let ph = ((h * scale).round() as u32).max(1);
    let mut pixmap = tiny_skia::Pixmap::new(pw, ph).ok_or("创建画布失败（尺寸过大）")?;
    resvg::render(
        &tree,
        tiny_skia::Transform::from_scale(scale, scale),
        &mut pixmap.as_mut(),
    );
    let rgba = RgbaImage::from_raw(pw, ph, pixmap.data().to_vec())
        .ok_or_else(|| "SVG 位图数据异常".to_string())?;
    Ok(DynamicImage::ImageRgba8(rgba))
}

/// 借用 ffmpeg 解码图片首帧（HEIC / AVIF 等 image crate 不支持的格式）
fn ffmpeg_decode_first_frame(input: &Path, bins: &Binaries) -> Result<DynamicImage, String> {
    let ffmpeg = bins.ffmpeg()?;
    let out = temp_path("png");
    let args = vec![
        "-y".to_string(),
        "-v".to_string(),
        "error".to_string(),
        "-i".to_string(),
        input.to_string_lossy().to_string(),
        "-frames:v".to_string(),
        "1".to_string(),
        out.to_string_lossy().to_string(),
    ];
    let (ok, output) = run_capture(ffmpeg, &args, 60)?;
    if !ok || !out.exists() {
        let _ = std::fs::remove_file(&out);
        return Err(format!(
            "该格式需要 ffmpeg 解码支持：{}",
            output.trim().chars().take(160).collect::<String>()
        ));
    }
    let image = image::ImageReader::open(&out)
        .map_err(|e| format!("读取解码结果失败：{e}"))?
        .decode()
        .map_err(|e| format!("解析解码结果失败：{e}"));
    let _ = std::fs::remove_file(&out);
    image
}

pub fn decode_static(input: &str, bins: &Binaries) -> Result<DynamicImage, String> {
    let path = Path::new(input);
    let ext = super::formats::extension(input);
    match ext.as_str() {
        "svg" => rasterize_svg(path),
        "heic" | "heif" | "avif" => ffmpeg_decode_first_frame(path, bins),
        _ => {
            let reader = image::ImageReader::open(path).map_err(|e| format!("读取图片失败：{e}"))?;
            let reader = reader
                .with_guessed_format()
                .map_err(|e| format!("识别图片格式失败：{e}"))?;
            reader.decode().map_err(|e| {
                if ext == "webp" {
                    format!("读取图片失败：{e}（该 WebP 可能为动态图，请转换首帧）")
                } else {
                    format!("读取图片失败：{e}")
                }
            })
        }
    }
}

/// 不支持透明通道的目标格式统一压到白底，避免出现黑块
pub fn flatten_for(img: DynamicImage, format: &str) -> DynamicImage {
    let needs_flatten = matches!(format, "jpg" | "jpeg" | "bmp" | "pdf");
    if !needs_flatten {
        return img;
    }
    if img.color().has_alpha() {
        let rgba = img.to_rgba8();
        let mut out = RgbaImage::new(rgba.width(), rgba.height());
        for (x, y, px) in rgba.enumerate_pixels() {
            let alpha = px[3] as u32;
            let blend = |c: u8| -> u8 {
                ((c as u32 * alpha + 255 * (255 - alpha)) / 255).min(255) as u8
            };
            out.put_pixel(x, y, image::Rgba([blend(px[0]), blend(px[1]), blend(px[2]), 255]));
        }
        DynamicImage::ImageRgba8(out)
    } else {
        img
    }
}

pub fn encode_jpeg_quality(img: &DynamicImage, quality: u8) -> Result<Vec<u8>, String> {
    let rgb = img.to_rgb8();
    let mut buffer = Vec::new();
    let mut encoder = JpegEncoder::new_with_quality(&mut buffer, quality.clamp(1, 100));
    encoder
        .encode_image(&DynamicImage::ImageRgb8(rgb))
        .map_err(|e| format!("JPEG 编码失败：{e}"))?;
    Ok(buffer)
}

pub fn encode_png(img: &DynamicImage) -> Result<Vec<u8>, String> {
    encode_png_level(img, 6)
}

fn encode_png_level(img: &DynamicImage, level: u8) -> Result<Vec<u8>, String> {
    let rgba = img.to_rgba8();
    let mut buffer = Vec::new();
    {
        let mut writer = BufWriter::new(&mut buffer);
        let encoder = PngEncoder::new_with_quality(
            &mut writer,
            CompressionType::Level(level),
            FilterType::Adaptive,
        );
        encoder
            .write_image(
                rgba.as_raw(),
                rgba.width(),
                rgba.height(),
                ExtendedColorType::Rgba8,
            )
            .map_err(|e| format!("PNG 编码失败：{e}"))?;
    }
    Ok(buffer)
}

/// 通过 ffmpeg 编码 WebP / AVIF（libwebp / libaom 的画质控制比纯 Rust 实现更完整）
pub fn ffmpeg_encode_image(
    img: &DynamicImage,
    output: &Path,
    format: &str,
    quality: u8,
    bins: &Binaries,
) -> Result<(), String> {
    let ffmpeg = bins.ffmpeg()?;
    let intermediate = temp_path("png");
    // 临时中转 PNG 只给 ffmpeg 读一次，用最低压缩档省掉无谓的 deflate 计算
    let png_bytes = encode_png_level(img, 1)?;
    std::fs::write(&intermediate, png_bytes)
        .map_err(|e| format!("写入临时图片失败：{e}"))?;

    let quality = quality.clamp(1, 100);
    let mut args = vec![
        "-y".to_string(),
        "-v".to_string(),
        "error".to_string(),
        "-i".to_string(),
        intermediate.to_string_lossy().to_string(),
        "-frames:v".to_string(),
        "1".to_string(),
    ];
    match format {
        "webp" => {
            args.extend([
                "-c:v".into(),
                "libwebp".into(),
                "-quality".into(),
                quality.to_string(),
                "-compression_level".into(),
                "4".into(),
                "-pix_fmt".into(),
                "yuva420p".into(),
            ]);
        }
        "avif" => {
            let crf = (((100 - quality) as f32) * 0.63).round().clamp(8.0, 63.0) as u32;
            args.extend([
                "-c:v".into(),
                "libaom-av1".into(),
                "-crf".into(),
                crf.to_string(),
                "-still-picture".into(),
                "1".into(),
                "-cpu-used".into(),
                "8".into(),
                "-pix_fmt".into(),
                "yuva420p".into(),
            ]);
        }
        other => {
            let _ = std::fs::remove_file(&intermediate);
            return Err(format!("不支持的 ffmpeg 图片编码格式：{other}"));
        }
    }
    args.push(output.to_string_lossy().to_string());
    let result = run_capture(ffmpeg, &args, 180);
    let _ = std::fs::remove_file(&intermediate);
    match result {
        Ok((true, _)) if output.exists() => Ok(()),
        Ok((_, log)) => Err(format!(
            "编码 {} 失败：{}",
            format.to_uppercase(),
            log.trim().chars().take(200).collect::<String>()
        )),
        Err(e) => Err(e),
    }
}

/// 写多尺寸 ICO（每帧用 PNG 压缩，Windows Vista 以上原生支持）
fn write_ico(img: &DynamicImage, output: &Path) -> Result<(), String> {
    const SIZES: [u32; 6] = [16, 32, 48, 64, 128, 256];
    let mut payloads: Vec<(u32, Vec<u8>)> = Vec::new();
    for size in SIZES {
        let square = img.resize_exact(size, size, ResizeFilter::Lanczos3).to_rgba8();
        let mut buffer = Vec::new();
        {
            let mut writer = BufWriter::new(&mut buffer);
            let encoder =
                PngEncoder::new_with_quality(&mut writer, CompressionType::Level(6), FilterType::Adaptive);
            encoder
                .write_image(
                    square.as_raw(),
                    size,
                    size,
                    ExtendedColorType::Rgba8,
                )
                .map_err(|e| format!("ICO 帧编码失败：{e}"))?;
        }
        payloads.push((size, buffer));
    }

    let mut out = Vec::new();
    out.extend_from_slice(&0u16.to_le_bytes()); // reserved
    out.extend_from_slice(&1u16.to_le_bytes()); // type icon
    out.extend_from_slice(&(payloads.len() as u16).to_le_bytes());
    let mut offset = 6 + payloads.len() * 16;
    for (size, data) in &payloads {
        let dimension = if *size >= 256 { 0u8 } else { *size as u8 };
        out.push(dimension);
        out.push(dimension);
        out.push(0); // palette
        out.push(0); // reserved
        out.extend_from_slice(&1u16.to_le_bytes()); // planes
        out.extend_from_slice(&32u16.to_le_bytes()); // bpp
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(offset as u32).to_le_bytes());
        offset += data.len();
    }
    for (_, data) in &payloads {
        out.extend_from_slice(data);
    }
    std::fs::write(output, out).map_err(|e| format!("写入 ICO 失败：{e}"))
}

/// JPEG 直接嵌入 PDF（DCTDecode），无需重新压缩
pub fn write_pdf_from_jpeg(jpeg: &[u8], width: u32, height: u32, output: &Path) -> Result<(), String> {
    let mut pdf: Vec<u8> = Vec::new();
    let mut offsets: Vec<usize> = Vec::new();
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let push_obj = |pdf: &mut Vec<u8>, offsets: &mut Vec<usize>, body: &[u8]| {
        offsets.push(pdf.len());
        pdf.extend_from_slice(body);
    };

    push_obj(
        &mut pdf,
        &mut offsets,
        b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n",
    );
    push_obj(
        &mut pdf,
        &mut offsets,
        b"2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n",
    );
    let page = format!(
        "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {w} {h}] \
         /Resources << /XObject << /Im0 5 0 R >> >> /Contents 4 0 R >>\nendobj\n",
        w = width,
        h = height
    );
    push_obj(&mut pdf, &mut offsets, page.as_bytes());

    let content = format!("q\n{w} 0 0 {h} 0 0 cm\n/Im0 Do\nQ\n", w = width, h = height);
    let content_obj = format!(
        "4 0 obj\n<< /Length {} >>\nstream\n{}\nendstream\nendobj\n",
        content.len(),
        content
    );
    push_obj(&mut pdf, &mut offsets, content_obj.as_bytes());

    offsets.push(pdf.len());
    pdf.extend_from_slice(
        format!(
            "5 0 obj\n<< /Type /XObject /Subtype /Image /Width {w} /Height {h} \
             /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {len} >>\nstream\n",
            w = width,
            h = height,
            len = jpeg.len()
        )
        .as_bytes(),
    );
    pdf.extend_from_slice(jpeg);
    pdf.extend_from_slice(b"\nendstream\nendobj\n");

    let xref_pos = pdf.len();
    let mut xref = String::from("xref\n0 6\n0000000000 65535 f \n");
    for offset in &offsets {
        xref.push_str(&format!("{offset:010} 00000 n \n"));
    }
    pdf.extend_from_slice(xref.as_bytes());
    pdf.extend_from_slice(
        format!(
            "trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref_pos}\n%%EOF\n"
        )
        .as_bytes(),
    );
    std::fs::write(output, pdf).map_err(|e| format!("写入 PDF 失败：{e}"))
}

pub fn write_pdf_from_image(img: &DynamicImage, output: &Path) -> Result<(), String> {
    let flat = flatten_for(img.clone(), "pdf").to_rgb8();
    let (width, height) = (flat.width(), flat.height());
    let jpeg = encode_jpeg_quality(&DynamicImage::ImageRgb8(flat), 92)?;
    write_pdf_from_jpeg(&jpeg, width, height, output)
}

/// PDF 渲染出的页面保存为高质量 JPEG
pub fn write_pdf_page_jpeg(img: &DynamicImage, output: &Path) -> Result<(), String> {
    let data = encode_jpeg_quality(&flatten_for(img.clone(), "jpg"), 92)?;
    std::fs::write(output, data).map_err(|e| format!("保存图片失败：{e}"))
}

/// 读取 GIF 的全部帧；失败时返回空
pub fn read_gif_frames(path: &Path) -> Result<Vec<(RgbaImage, u32)>, String> {
    let file = File::open(path).map_err(|e| format!("读取动图失败：{e}"))?;
    let decoder = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file))
        .map_err(|e| format!("解码动图失败：{e}"))?;
    let frames = decoder
        .into_frames()
        .collect_frames()
        .map_err(|e| format!("解析动图帧失败：{e}"))?;
    Ok(frames
        .into_iter()
        .map(|frame: Frame| {
            let (num, den) = frame.delay().numer_denom_ms();
            let delay = if den == 0 { 100 } else { (num / den).max(20) };
            (frame.into_buffer(), delay)
        })
        .collect())
}

/// 把帧序列编码为 GIF 字节
pub fn encode_gif_frames(frames: &[(RgbaImage, u32)]) -> Result<Vec<u8>, String> {
    let mut buffer = Vec::new();
    {
        let mut encoder = GifEncoder::new(BufWriter::new(&mut buffer));
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|e| format!("设置动图循环失败：{e}"))?;
        for (buffer_frame, delay) in frames.iter() {
            encoder
                .encode_frame(Frame::from_parts(
                    buffer_frame.clone(),
                    0,
                    0,
                    Delay::from_numer_denom_ms(*delay, 1),
                ))
                .map_err(|e| format!("写入 GIF 帧失败：{e}"))?;
        }
    }
    Ok(buffer)
}

fn write_gif_frames(frames: &[(RgbaImage, u32)], output: &Path) -> Result<(), String> {
    let data = encode_gif_frames(frames)?;
    std::fs::write(output, data).map_err(|e| format!("保存 GIF 失败：{e}"))
}

fn encode_static(img: &DynamicImage, output: &Path, format: &str, bins: &Binaries) -> Result<(), String> {
    match format {
        "jpg" | "jpeg" => {
            let data = encode_jpeg_quality(&flatten_for(img.clone(), "jpg"), 95)?;
            std::fs::write(output, data).map_err(|e| format!("写入 JPEG 失败：{e}"))
        }
        "png" => {
            let data = encode_png(img)?;
            std::fs::write(output, data).map_err(|e| format!("写入 PNG 失败：{e}"))
        }
        "webp" => ffmpeg_encode_image(img, output, "webp", 90, bins),
        "avif" => ffmpeg_encode_image(img, output, "avif", 80, bins),
        "bmp" => img
            .to_rgb8()
            .save_with_format(output, ImageFormat::Bmp)
            .map_err(|e| format!("写入 BMP 失败：{e}")),
        "tif" | "tiff" => img
            .to_rgba8()
            .save_with_format(output, ImageFormat::Tiff)
            .map_err(|e| format!("写入 TIFF 失败：{e}")),
        "gif" => {
            let rgba = flatten_for(img.clone(), "png").to_rgba8();
            let file = File::create(output).map_err(|e| format!("创建 GIF 失败：{e}"))?;
            let mut encoder = GifEncoder::new(BufWriter::new(file));
            encoder
                .encode(&rgba, rgba.width(), rgba.height(), ExtendedColorType::Rgba8)
                .map_err(|e| format!("写入 GIF 失败：{e}"))
        }
        "ico" => write_ico(img, output),
        "pdf" => write_pdf_from_image(img, output),
        other => Err(format!("暂不支持的图片目标格式：{other}")),
    }
}

pub fn convert(
    input: &str,
    output: &Path,
    format: &str,
    bins: &Binaries,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    let ext = super::formats::extension(input);
    let target = if format == "jpeg" { "jpg" } else { format };

    if ext == "gif" {
        if let Ok(frames) = read_gif_frames(Path::new(input)) {
            if frames.len() > 1 {
                if target == "gif" {
                    progress(40, &format!("正在保留 {} 帧动画...", frames.len()));
                    write_gif_frames(&frames, output)?;
                    progress(100, "转换完成");
                    return Ok(format!("动图转换成功（保留 {} 帧）", frames.len()));
                }
                if target == "webp" {
                    progress(40, "正在转码动图...");
                    let ffmpeg = bins.ffmpeg()?;
                    let args = vec![
                        "-y".into(),
                        "-v".into(),
                        "error".into(),
                        "-i".into(),
                        input.to_string(),
                        "-loop".into(),
                        "0".into(),
                        "-c:v".into(),
                        "libwebp_anim".into(),
                        "-quality".into(),
                        "85".into(),
                        output.to_string_lossy().to_string(),
                    ];
                    let (ok, log) = run_capture(ffmpeg, &args, 180)?;
                    if !ok || !output.exists() {
                        return Err(format!(
                            "动图转 WebP 失败：{}",
                            log.trim().chars().take(160).collect::<String>()
                        ));
                    }
                    progress(100, "转换完成");
                    return Ok(format!("动图转换成功（{} 帧 WebP）", frames.len()));
                }
                // 其余格式只能取首帧
                let first = DynamicImage::ImageRgba8(frames[0].0.clone());
                encode_static(&first, output, target, bins)?;
                progress(100, "转换完成");
                return Ok(format!(
                    "图片转换成功（动图仅保留第 1 帧，原图共 {} 帧）",
                    frames.len()
                ));
            }
        }
    }

    progress(15, "正在读取图片...");
    let img = decode_static(input, bins)?;
    progress(55, "正在转换格式...");
    encode_static(&img, output, target, bins)?;
    progress(100, "转换完成");
    Ok("图片转换成功".to_string())
}
