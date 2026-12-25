//! 全矩阵真实文件测试（默认 ignore，按需运行）：
//! cargo test --release exhaustive_matrix -- --ignored --nocapture

use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use super::*;

#[test]
#[ignore]
fn exhaustive_matrix() {
    let root = std::env::temp_dir().join(format!("fc_matrix_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let bins = binaries::Binaries::detect(Some(manifest_dir));
    let has_office = bins.soffice.is_some();
    println!(
        "== 依赖探测: pdfium={} ffmpeg={:?} soffice={:?} ==",
        bins.has_pdf(),
        bins.ffmpeg,
        bins.soffice
    );
    assert!(bins.has_pdf(), "pdfium.dll 必须可用");
    assert!(bins.ffmpeg.is_some(), "ffmpeg 必须可用");
    let ff = bins.ffmpeg.as_ref().unwrap().clone();

    let samples_dir = root.join("samples");
    std::fs::create_dir_all(&samples_dir).unwrap();
    let cancel = AtomicBool::new(false);

    // 1. 主图 960x640（testsrc2 富纹理）
    let png_master = samples_dir.join("master.png");
    let out = Command::new(&ff)
        .args([
            "-y", "-v", "error", "-f", "lavfi", "-i",
            "testsrc2=size=960x640:duration=1:rate=10", "-frames:v", "1",
        ])
        .arg(&png_master)
        .output()
        .unwrap();
    assert!(out.status.success(), "生成主图失败");

    // 2. 派生图片格式样本
    let mut samples: Vec<String> = Vec::new();
    for t in ["png", "jpg", "bmp", "tif", "gif", "webp", "ico", "avif"] {
        let out = samples_dir.join(format!("from_png.{t}"));
        let mut noop = |_p: u32, _m: &str| {};
        match convert_one(
            png_master.to_str().unwrap(),
            &out,
            t,
            &bins,
            &cancel,
            &mut noop,
        ) {
            Ok(_) if out.is_file() => samples.push(out.to_string_lossy().to_string()),
            Ok(_) => println!("[样本提示] png→{t} 未生成固定文件名（多帧拆分）"),
            Err(e) => println!("[样本生成失败] png→{t}: {e}"),
        }
    }
    let svg = samples_dir.join("vector.svg");
    std::fs::write(
        &svg,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="240" height="160"><rect width="240" height="160" fill="#4f7cff"/><circle cx="80" cy="80" r="50" fill="#d6f94a"/><path d="M130 40 L210 80 L130 120 Z" fill="white"/></svg>"##,
    )
    .unwrap();
    samples.push(svg.to_string_lossy().to_string());

    // 动图 GIF 样本（2 秒 20 帧动画）
    let anim_gif = samples_dir.join("anim.gif");
    let out = Command::new(&ff)
        .args([
            "-y", "-v", "error", "-f", "lavfi", "-i",
            "testsrc2=size=320x240:rate=10:duration=2", "-loop", "0",
        ])
        .arg(&anim_gif)
        .output()
        .unwrap();
    if out.status.success() && anim_gif.is_file() {
        samples.push(anim_gif.to_string_lossy().to_string());
    }

    // HEIC 生成能力探测（ffmpeg 构建可能不含 heif muxer）
    {
        let heic = samples_dir.join("sample.heic");
        let out = Command::new(&ff)
            .args([
                "-y", "-v", "error", "-f", "lavfi", "-i", "color=c=royalblue:s=320x240:d=1",
                "-frames:v", "1", "-c:v", "libx265", "-tag:v", "hvc1", "-f", "heif",
            ])
            .arg(&heic)
            .output()
            .unwrap();
        if out.status.success() && heic.is_file() {
            samples.push(heic.to_string_lossy().to_string());
        } else {
            println!(
                "[环境提示] 随包 ffmpeg 不含 HEIF 封装器，无法自造 HEIC 样本：{}",
                String::from_utf8_lossy(&out.stderr).chars().take(120).collect::<String>()
            );
        }
    }

    // 3. 视频与音频样本
    let mp4_master = samples_dir.join("clip.mp4");
    let out = Command::new(&ff)
        .args([
            "-y", "-v", "error", "-f", "lavfi", "-i",
            "testsrc2=size=480x360:rate=24:duration=4", "-f", "lavfi", "-i",
            "sine=frequency=440:duration=4", "-c:v", "libx264", "-pix_fmt", "yuv420p",
            "-c:a", "aac", "-shortest",
        ])
        .arg(&mp4_master)
        .output()
        .unwrap();
    assert!(out.status.success(), "生成测试视频失败");
    samples.push(mp4_master.to_string_lossy().to_string());

    for (ext, vcodec, acodec) in [
        ("mkv", "libx264", "aac"),
        ("mov", "libx264", "aac"),
        ("avi", "mpeg4", "mp3"),
        ("webm", "libvpx-vp9", "libopus"),
        ("flv", "flv", "mp3"),
        ("ts", "mpeg2video", "mp2"),
        ("mpg", "mpeg2video", "mp2"),
        ("m4v", "libx264", "aac"),
    ] {
        let p = samples_dir.join(format!("clip_sample.{ext}"));
        let out = Command::new(&ff)
            .args([
                "-y", "-v", "error", "-i",
                mp4_master.to_str().unwrap(),
                "-t", "3", "-c:v", vcodec, "-c:a", acodec,
            ])
            .arg(&p)
            .output()
            .unwrap();
        if out.status.success() && p.is_file() {
            samples.push(p.to_string_lossy().to_string());
        } else {
            println!(
                "[样本跳过] 视频容器 {ext}: {}",
                String::from_utf8_lossy(&out.stderr).chars().take(140).collect::<String>()
            );
        }
    }

    let wav_master = samples_dir.join("tone.wav");
    let out = Command::new(&ff)
        .args([
            "-y", "-v", "error", "-f", "lavfi", "-i",
            "sine=frequency=440:duration=5", "-ar", "44100",
        ])
        .arg(&wav_master)
        .output()
        .unwrap();
    assert!(out.status.success());
    samples.push(wav_master.to_string_lossy().to_string());
    for (ext, acodec) in [
        ("mp3", "libmp3lame"),
        ("flac", "flac"),
        ("m4a", "aac"),
        ("ogg", "libvorbis"),
        ("opus", "libopus"),
        ("aac", "aac"),
        ("wma", "wmav2"),
    ] {
        let p = samples_dir.join(format!("tone_sample.{ext}"));
        let out = Command::new(&ff)
            .args([
                "-y", "-v", "error", "-i", wav_master.to_str().unwrap(),
                "-c:a", acodec,
            ])
            .arg(&p)
            .output()
            .unwrap();
        if out.status.success() && p.is_file() {
            samples.push(p.to_string_lossy().to_string());
        } else {
            println!("[样本跳过] 音频编码 {ext}: {}", String::from_utf8_lossy(&out.stderr).chars().take(140).collect::<String>());
        }
    }

    // 4. PDF 样本：单页图片 PDF + 双页文字 PDF
    {
        let pdf_from_img = samples_dir.join("from_png.pdf");
        let mut noop = |_p: u32, _m: &str| {};
        convert_one(
            png_master.to_str().unwrap(),
            &pdf_from_img,
            "pdf",
            &bins,
            &cancel,
            &mut noop,
        )
        .expect("png→pdf 样本");
        samples.push(pdf_from_img.to_string_lossy().to_string());

        let s1 = b"BT /F1 28 Tf 60 720 Td (Hello PDF Page One) Tj ET";
        let s2 = b"BT /F1 28 Tf 60 720 Td (Hello PDF Page Two) Tj ET";
        let mut pdf: Vec<u8> = b"%PDF-1.4\n".to_vec();
        let mut offsets: Vec<usize> = vec![0; 8];
        offsets[1] = pdf.len();
        pdf.extend_from_slice(b"1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n");
        offsets[2] = pdf.len();
        pdf.extend_from_slice(b"2 0 obj << /Type /Pages /Kids [3 0 R 5 0 R] /Count 2 >> endobj\n");
        offsets[3] = pdf.len();
        pdf.extend_from_slice(b"3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 7 0 R >> >> /Contents 4 0 R >> endobj\n");
        offsets[4] = pdf.len();
        pdf.extend_from_slice(format!("4 0 obj << /Length {} >> stream\n", s1.len()).as_bytes());
        pdf.extend_from_slice(s1);
        pdf.extend_from_slice(b"\nendstream endobj\n");
        offsets[5] = pdf.len();
        pdf.extend_from_slice(b"5 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 7 0 R >> >> /Contents 6 0 R >> endobj\n");
        offsets[6] = pdf.len();
        pdf.extend_from_slice(format!("6 0 obj << /Length {} >> stream\n", s2.len()).as_bytes());
        pdf.extend_from_slice(s2);
        pdf.extend_from_slice(b"\nendstream endobj\n");
        offsets[7] = pdf.len();
        pdf.extend_from_slice(b"7 0 obj << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> endobj\n");
        let xref = pdf.len();
        pdf.extend_from_slice(b"xref\n0 8\n0000000000 65535 f \n");
        for i in 1..8 {
            pdf.extend_from_slice(format!("{:010} 00000 n \n", offsets[i]).as_bytes());
        }
        pdf.extend_from_slice(
            format!("trailer << /Size 8 /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
        );
        let pdf_text = samples_dir.join("two_pages.pdf");
        std::fs::write(&pdf_text, &pdf).unwrap();
        samples.push(pdf_text.to_string_lossy().to_string());
    }

    // 5. Office 与文本与归档样本
    {
        let docx = samples_dir.join("doc_sample.docx");
        ooxml::write_docx(
            &[
                "格式转换测试标题".to_string(),
                "第一段内容 Hello World".to_string(),
                "第二段数据 12345".to_string(),
            ],
            &docx,
        )
        .unwrap();
        samples.push(docx.to_string_lossy().to_string());

        let xlsx = samples_dir.join("sheet_sample.xlsx");
        ooxml::write_xlsx_rows(
            &[
                vec!["姓名".into(), "分数".into()],
                vec!["张三".into(), "92".into()],
                vec!["李四".into(), "88".into()],
            ],
            &xlsx,
        )
        .unwrap();
        samples.push(xlsx.to_string_lossy().to_string());

        let zip_path = samples_dir.join("pack.zip");
        {
            let f = std::fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(f);
            let opts: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default();
            zw.start_file("inner.txt", opts).unwrap();
            use std::io::Write;
            zw.write_all(b"zip inner content").unwrap();
            zw.finish().unwrap();
        }
        samples.push(zip_path.to_string_lossy().to_string());
    }

    let text_samples: &[(&str, &str)] = &[
        ("txt", "纯文本标题\n第二行内容\n第三行"),
        ("log", "2026-12-25 INFO started\n2026-12-25 ERROR failed"),
        ("ini", "[section]\nkey=value\nport=8080"),
        ("cfg", "server_host=localhost\n"),
        ("conf", "timeout=30\nretries=3\n"),
        ("md", "# 标题\n\n**加粗** 与 *斜体*\n\n- 项目1\n- 项目2\n"),
        ("markdown", "# Markdown\n\n正文段落"),
        ("html", "<html><body><h1>标题</h1><p>段落<strong>加粗</strong></p><script>var a=1;</script></body></html>"),
        ("htm", "<html><body><p>简短段落</p></body></html>"),
        ("json", r#"[{"name":"张三","age":30,"city":"北京"},{"name":"李四","age":25,"city":"上海"}]"#),
        ("csv", "name,age,city\n张三,30,北京\n李四,25,上海"),
        ("tsv", "name\tage\n张三\t30"),
        ("yaml", "name: 测试\nitems:\n  - a\n  - b\n"),
        ("yml", "key: value\nnum: 42\n"),
        ("xml", "<?xml version=\"1.0\"?><root><item id=\"1\">内容</item></root>"),
    ];
    for (ext, content) in text_samples {
        let p = samples_dir.join(format!("text_sample.{ext}"));
        std::fs::write(&p, content).unwrap();
        samples.push(p.to_string_lossy().to_string());
    }

    // 6. 汇总全部开放方向（转换 + 压缩）
    struct Case {
        kind: String,
        input: String,
        target: String,
        seq: usize,
    }
    let mut cases: Vec<Case> = Vec::new();
    for (i, input) in samples.iter().enumerate() {
        for opt in outputs_for(input, has_office) {
            cases.push(Case {
                kind: "convert".into(),
                input: input.clone(),
                target: opt.format,
                seq: cases.len(),
            });
        }
        for opt in compress_outputs_for(input) {
            cases.push(Case {
                kind: "compress".into(),
                input: input.clone(),
                target: opt.format,
                seq: cases.len(),
            });
        }
        let _ = i;
    }
    println!(
        "== 样本 {} 个，共 {} 个开放方向任务（4 线程并发）==",
        samples.len(),
        cases.len()
    );

    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<(bool, String, String, u128)>> = Mutex::new(Vec::new());
    let t_start = Instant::now();
    std::thread::scope(|scope| {
        for _ in 0..4 {
            let next = &next;
            let cases = &cases;
            let results = &results;
            let bins = &bins;
            let root = &root;
            scope.spawn(move || loop {
                let idx = next.fetch_add(1, Ordering::Relaxed);
                if idx >= cases.len() {
                    break;
                }
                let c = &cases[idx];
                let out_dir = root.join("out").join(format!("case_{:04}", c.seq));
                std::fs::create_dir_all(&out_dir).unwrap();
                let out = out_dir.join(format!("out.{}", c.target));
                let cancel = AtomicBool::new(false);
                let mut noop = |_p: u32, _m: &str| {};
                let t0 = Instant::now();
                let res = if c.kind == "compress" {
                    let cat = formats::detect_category(&c.input);
                    let ext = formats::extension(&c.input);
                    let target_bytes = if cat == "image" {
                        if ext == "gif" { 150_000 } else { 60_000 }
                    } else if cat == "video" {
                        350_000
                    } else {
                        90_000
                    };
                    compress_one(&c.input, &out, target_bytes, &c.target, bins, &cancel, &mut noop)
                } else {
                    convert_one(&c.input, &out, &c.target, bins, &cancel, &mut noop)
                };
                let ms = t0.elapsed().as_millis();

                let check = match res {
                    Err(e) => {
                        // 纯图片 PDF 无文字层，转 docx/xlsx 明确提示「可能是扫描件」属于业务预期拒绝
                        let expected_reject = formats::extension(&c.input) == "pdf"
                            && e.contains("没有可提取的文本")
                            && c.input.ends_with("from_png.pdf");
                        if expected_reject {
                            (true, "预期拒绝：纯图PDF无文字层".to_string())
                        } else {
                            (false, e)
                        }
                    }
                    Ok(msg) => {
                        let size = std::fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
                        let any_file = std::fs::read_dir(&out_dir)
                            .map(|rd| rd.flatten().any(|e| e.path().is_file()))
                            .unwrap_or(false);
                        if size == 0 && !any_file {
                            (false, format!("返回成功但无产物（{msg}）"))
                        } else {
                            let v = verify_artifact(&out_dir, &c.target);
                            if v.0
                                && c.input.ends_with("two_pages.pdf")
                                && (c.target == "docx" || c.target == "xlsx")
                            {
                                // 文字型 PDF 转 Office 必须真实提取到文字
                                let has_text = if c.target == "docx" {
                                    ooxml::read_docx_lines(&out)
                                        .map(|lines| lines.join(" ").contains("Hello PDF"))
                                        .unwrap_or(false)
                                } else {
                                    ooxml::read_xlsx_rows(&out)
                                        .map(|rows| format!("{rows:?}").contains("Hello PDF"))
                                        .unwrap_or(false)
                                };
                                if !has_text {
                                    (false, "文字 PDF 转出的 Office 未包含原文内容".to_string())
                                } else {
                                    v
                                }
                            } else {
                                v
                            }
                        }
                    }
                };
                let label = format!(
                    "{} → {} ({})",
                    formats::file_name(&c.input),
                    c.target,
                    c.kind
                );
                results.lock().unwrap().push((check.0, label, check.1, ms));
            });
        }
    });

    let results = results.into_inner().unwrap();
    let failed: Vec<_> = results.iter().filter(|r| !r.0).collect();
    let passed = results.len() - failed.len();
    let elapsed = t_start.elapsed().as_secs_f64();

    println!("\n================ 全矩阵测试报告 ================");
    println!(
        "总方向数: {} | 通过: {} | 失败: {} | 4线程并发总耗时: {:.1}s",
        results.len(),
        passed,
        failed.len(),
        elapsed
    );
    if !failed.is_empty() {
        println!("---- 失败明细 ----");
        for (_, name, reason, ms) in &failed {
            println!("[FAIL] {name} ({ms}ms): {reason}");
        }
    }
    let mut by_time: Vec<_> = results.iter().collect();
    by_time.sort_by_key(|r| std::cmp::Reverse(r.3));
    println!("---- 最慢的 10 个方向 ----");
    for (ok, name, info, ms) in by_time.iter().take(10) {
        println!(
            "{} {}: {}ms ({})",
            if *ok { "OK" } else { "FAIL" },
            name,
            ms,
            info
        );
    }

    let mut report = format!("total={} pass={} fail={}\n", results.len(), passed, failed.len());
    for (ok, name, info, ms) in &results {
        report.push_str(&format!(
            "{} {} | {}ms | {}\n",
            if *ok { "PASS" } else { "FAIL" },
            name,
            ms,
            info
        ));
    }
    let keep = manifest_dir.join("target");
    let _ = std::fs::create_dir_all(&keep);
    std::fs::write(keep.join("matrix_report.txt"), &report).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(failed.is_empty(), "共有 {} 个转换方向失败", failed.len());
}

fn verify_artifact(dir: &std::path::Path, target: &str) -> (bool, String) {
    let files: Vec<_> = std::fs::read_dir(dir)
        .map(|r| r.flatten().map(|e| e.path()).filter(|p| p.is_file()).collect())
        .unwrap_or_default();
    if files.is_empty() {
        return (false, "输出目录为空".into());
    }
    for p in &files {
        match target {
            "png" | "jpg" | "jpeg" | "bmp" | "gif" | "tif" | "tiff" | "ico" | "webp" => {
                if image::open(p).is_err() {
                    return (false, format!("图像无法解码: {}", p.display()));
                }
            }
            "pdf" => {
                let data = std::fs::read(p).unwrap_or_default();
                if data.len() < 8 || &data[0..5] != b"%PDF-" {
                    return (false, "PDF 头无效".into());
                }
            }
            "docx" | "xlsx" => {
                if std::fs::File::open(p)
                    .ok()
                    .and_then(|f| zip::ZipArchive::new(f).ok())
                    .is_none()
                {
                    return (false, format!("{target} 不是有效 zip 容器"));
                }
            }
            "json" => {
                let txt = std::fs::read_to_string(p).unwrap_or_default();
                if serde_json::from_str::<serde_json::Value>(&txt).is_err() {
                    return (false, "输出不是合法 JSON".into());
                }
            }
            "avif" => {
                let data = std::fs::read(p).unwrap_or_default();
                if data.len() < 12 || &data[4..8] != b"ftyp" {
                    return (false, "AVIF 缺少 ftyp box".into());
                }
            }
            "mp3" | "m4a" | "aac" | "ogg" | "opus" | "wav" | "flac" | "mp4" | "mkv" | "webm" | "mov"
            | "avi" => {
                if std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) < 64 {
                    return (false, "媒体产物过小(<64B)".into());
                }
            }
            _ => {
                if target == "mpg" || target == "avi" || target == "flv" || target == "ts" {
                    if std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) < 64 {
                        return (false, "媒体产物过小(<64B)".into());
                    }
                }
                if std::fs::metadata(p).map(|m| m.len()).unwrap_or(0) == 0 {
                    return (false, "空文件".into());
                }
            }
        }
    }
    (true, format!("{} 个产物", files.len()))
}
