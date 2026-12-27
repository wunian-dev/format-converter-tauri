//! LibreOffice Office 全矩阵实测（默认 ignore，按需运行）：
//! cargo test office_libreoffice_matrix -- --ignored --nocapture

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use super::*;

#[test]
#[ignore]
fn office_libreoffice_matrix() {
    let root = std::env::temp_dir().join(format!("fc_office_matrix_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let bins = binaries::Binaries::detect(Some(std::path::Path::new(env!("CARGO_MANIFEST_DIR"))));
    let soffice = bins.soffice.clone().expect("本机必须已安装并检测到 LibreOffice");
    println!("== LibreOffice 路径: {:?} ==", soffice);

    let samples_dir = root.join("samples");
    std::fs::create_dir_all(&samples_dir).unwrap();

    // 通过 LibreOffice 自身转换 flat XML 生成合法的真实样本（含旧版二进制 doc/xls/ppt）
    let fodt = samples_dir.join("writer.fodt");
    std::fs::write(
        &fodt,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.text">
<office:body><office:text>
<text:h text:outline-level="1">格式转换标题</text:h>
<text:p>第一段正文 Hello World 123</text:p>
<text:p>第二段正文测试数据</text:p>
</office:text></office:body></office:document>"#,
    )
    .unwrap();

    let fods = samples_dir.join("calc.fods");
    std::fs::write(
        &fods,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:officeooo="http://openoffice.org/2009/office" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">
<office:body><office:spreadsheet><table:table table:name="Sheet1">
<table:table-row><table:table-cell office:value-type="string"><text:p>姓名</text:p></table:table-cell><table:table-cell office:value-type="string"><text:p>分数</text:p></table:table-cell></table:table-row>
<table:table-row><table:table-cell office:value-type="string"><text:p>张三</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="92"><text:p>92</text:p></table:table-cell></table:table-row>
<table:table-row><table:table-cell office:value-type="string"><text:p>李四</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="88"><text:p>88</text:p></table:table-cell></table:table-row>
</table:table></office:spreadsheet></office:body></office:document>"#,
    )
    .unwrap();

    let fodp = samples_dir.join("impress.fodp");
    std::fs::write(
        &fodp,
        r#"<?xml version="1.0" encoding="UTF-8"?>
<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:presentation="urn:oasis:names:tc:opendocument:xmlns:presentation:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.presentation">
<office:body><office:presentation>
<draw:page draw:name="page1"><draw:frame svg:x="2cm" svg:y="3cm" svg:width="20cm" svg:height="4cm"><draw:text-box><text:p>幻灯片标题页 一</text:p></draw:text-box></draw:frame></draw:page>
<draw:page draw:name="page2"><draw:frame svg:x="2cm" svg:y="3cm" svg:width="20cm" svg:height="4cm"><draw:text-box><text:p>第二页正文要点</text:p></draw:text-box></draw:frame></draw:page>
</office:presentation></office:body></office:document>"#,
    )
    .unwrap();

    let mut samples: Vec<String> = Vec::new();
    // 用系统正常 profile 串行生成样本（测试前置，避免干扰并发测试本身）
    let bootstrap_targets = [
        (&fodt, vec!["doc", "docx", "odt", "rtf"]),
        (&fods, vec!["xls", "xlsx", "ods"]),
        (&fodp, vec!["ppt", "pptx", "odp"]),
    ];
    for (src, exts) in bootstrap_targets {
        for ext in exts {
            let profile = root.join(format!("boot_profile_{ext}"));
            let profile_uri = format!("file:///{}", profile.to_string_lossy().replace('\\', "/"));
            let args = vec![
                format!("-env:UserInstallation={profile_uri}"),
                "--headless".into(),
                "--norestore".into(),
                "--convert-to".into(),
                ext.to_string(),
                "--outdir".into(),
                samples_dir.to_string_lossy().to_string(),
                src.to_string_lossy().to_string(),
            ];
            let out = process::run_capture(&soffice, &args, 120).unwrap();
            let generated = samples_dir.join(format!("{}.{ext}", formats::stem(&src.to_string_lossy())));
            assert!(
                out.0 && generated.is_file(),
                "LibreOffice 生成样本 {ext} 失败: {out:?}"
            );
            samples.push(generated.to_string_lossy().to_string());
        }
    }
    // 原生可测的额外样本：xlsm / csv / tsv
    let xlsm = samples_dir.join("macro_sample.xlsm");
    std::fs::copy(samples_dir.join("calc.xlsx"), &xlsm).unwrap();
    samples.push(xlsm.to_string_lossy().to_string());

    let csv = samples_dir.join("data.csv");
    std::fs::write(&csv, "name,age,city\n张三,30,北京\n李四,25,上海").unwrap();
    samples.push(csv.to_string_lossy().to_string());
    let tsv = samples_dir.join("data.tsv");
    std::fs::write(&tsv, "name\tage\n张三\t30").unwrap();
    samples.push(tsv.to_string_lossy().to_string());

    // GB18030/GBK 中文账单样本（支付宝、银行导出常见编码）
    let (gbk_csv_bytes, _, _) = encoding_rs::GB18030.encode(
        "------------------------------------------------------------------------------------\n导出信息：\n姓名：黄海强\n------------------------------------------------------------------------------------\n交易时间,交易分类,交易对方,金额\n2026-11-01 12:00:00,餐饮美食,某商户,-12.50\n",
    );
    let gbk_csv = samples_dir.join("gbk_bill.csv");
    std::fs::write(&gbk_csv, &gbk_csv_bytes).unwrap();
    samples.push(gbk_csv.to_string_lossy().to_string());
    let (gbk_tsv_bytes, _, _) = encoding_rs::GB18030.encode("姓名\t金额\n张三\t88.00");
    let gbk_tsv = samples_dir.join("gbk_bill.tsv");
    std::fs::write(&gbk_tsv, &gbk_tsv_bytes).unwrap();
    samples.push(gbk_tsv.to_string_lossy().to_string());

    println!("== Office 输入样本 {} 个: {:?} ==", samples.len(), samples.iter().map(|s| formats::file_name(s)).collect::<Vec<_>>());

    struct Case {
        input: String,
        target: String,
        seq: usize,
    }
    let mut cases: Vec<Case> = Vec::new();
    for input in &samples {
        for opt in outputs_for(input, true) {
            cases.push(Case {
                input: input.clone(),
                target: opt.format,
                seq: cases.len(),
            });
        }
    }
    println!("== 共 {} 个 Office 转换方向，4 线程并发实测 ==", cases.len());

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
                let res = convert_one(&c.input, &out, &c.target, bins, &cancel, &mut noop);
                let ms = t0.elapsed().as_millis();
                let check = match res {
                    Err(e) => (false, e),
                    Ok(_) => verify_office_artifact(&out, &c.target, &c.input),
                };
                let label = format!("{} → {} ({})", formats::file_name(&c.input), c.target, formats::extension(&c.input));
                results.lock().unwrap().push((check.0, label, check.1, ms));
            });
        }
    });

    let results = results.into_inner().unwrap();
    let failed: Vec<_> = results.iter().filter(|r| !r.0).collect();
    let passed = results.len() - failed.len();
    println!("\n================ Office 全矩阵报告 ================");
    println!(
        "总方向数: {} | 通过: {} | 失败: {} | 4线程总耗时: {:.1}s",
        results.len(),
        passed,
        failed.len(),
        t_start.elapsed().as_secs_f64()
    );
    for (ok, name, info, ms) in &results {
        if !*ok {
            println!("[FAIL] {name} ({ms}ms): {info}");
        }
    }
    let mut by_time: Vec<_> = results.iter().collect();
    by_time.sort_by_key(|r| std::cmp::Reverse(r.3));
    println!("---- 最慢的 10 个方向 ----");
    for (ok, name, info, ms) in by_time.iter().take(10) {
        println!("{} {}: {}ms ({})", if *ok { "OK" } else { "FAIL" }, name, ms, info);
    }

    let mut report = format!("total={} pass={} fail={}\n", results.len(), passed, failed.len());
    for (ok, name, info, ms) in &results {
        report.push_str(&format!("{} {} | {}ms | {}\n", if *ok { "PASS" } else { "FAIL" }, name, ms, info));
    }
    let keep = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    std::fs::write(keep.join("office_matrix_report.txt"), &report).unwrap();
    let _ = std::fs::remove_dir_all(&root);
    assert!(failed.is_empty(), "Office 矩阵有 {} 个失败方向", failed.len());
}

fn verify_office_artifact(out: &std::path::Path, target: &str, input: &str) -> (bool, String) {
    let size = std::fs::metadata(out).map(|m| m.len()).unwrap_or(0);
    if size == 0 {
        return (false, "输出为空文件".into());
    }
    let data = std::fs::read(out).unwrap_or_default();
    match target {
        "pdf" => {
            if data.len() < 200 || &data[0..5] != b"%PDF-" {
                return (false, "PDF 产物无效".into());
            }
            (true, format!("PDF {}B", data.len()))
        }
        "docx" | "xlsx" | "pptx" | "odt" | "ods" | "odp" => {
            if data.len() < 4 || &data[0..2] != b"PK" {
                return (false, "OOXML/ODF 缺少 PK 头".into());
            }
            if target == "docx" {
                match ooxml::read_docx_lines(out) {
                    Ok(lines) if lines.iter().any(|l| !l.trim().is_empty()) => {
                        (true, format!("docx 回读 {} 段非空文本", lines.len()))
                    }
                    other => (false, format!("docx 回读异常: {other:?}")),
                }
            } else if target == "xlsx" {
                match ooxml::read_xlsx_rows(out) {
                    Ok(rows) if !rows.is_empty() => (true, format!("xlsx 回读 {} 行", rows.len())),
                    other => (false, format!("xlsx 回读异常: {other:?}")),
                }
            } else {
                (true, "容器头有效".into())
            }
        }
        "png" | "jpg" => match image::open(out) {
            Ok(img) => (true, format!("图片可解码 {}x{}", img.width(), img.height())),
            Err(e) => (false, format!("图片解码失败: {e}")),
        },
        "rtf" => {
            if data.len() < 6 || &data[0..5] != b"{\\rtf" {
                return (false, "RTF 头无效".into());
            }
            (true, "RTF 头有效".into())
        }
        "csv" | "txt" | "md" | "html" => {
            let text = String::from_utf8_lossy(&data);
            if text.trim().is_empty() {
                return (false, "文本产物全空".into());
            }
            // GBK/GB18030 样本的文本产物必须保留中文，而不是 latin1 乱码
            if formats::file_name(input).starts_with("gbk_bill")
                && !text.contains("黄海强")
                && !text.contains("餐饮美食")
                && !text.contains("张三")
            {
                return (false, format!("中文内容丢失或乱码：{}", text.chars().take(80).collect::<String>()));
            }
            (true, format!("文本 {} 字符", text.chars().count()))
        }
        other => {
            if size < 32 { (false, format!("未知目标 {other} 产物过小")) } else { (true, format!("{}B", size)) }
        }
    }
}
