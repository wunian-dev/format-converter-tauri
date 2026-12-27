//! 文本 / 结构化数据转换：txt、md、html、json、csv、yaml、xml、ini、log

use std::collections::BTreeSet;
use std::path::Path;

use regex::Regex;
use serde_json::{Map, Value};

/// 真实支持的转换矩阵：只列出真正做得到的组合，避免「改个扩展名」的假成功
pub fn supported_outputs(ext: &str) -> Vec<&'static str> {
    match ext {
        "txt" | "log" | "ini" | "cfg" | "conf" => vec!["txt", "md", "html"],
        "md" | "markdown" => vec!["txt", "md", "html"],
        "html" | "htm" => vec!["txt", "md", "html"],
        "json" => vec!["json", "txt", "csv", "yaml"],
        "yaml" | "yml" => vec!["yaml", "txt", "json"],
        "csv" => vec!["csv", "txt", "json"],
        "tsv" => vec!["csv", "txt", "json"],
        "xml" => vec!["xml", "txt"],
        _ => vec![],
    }
}

fn alias(ext: &str) -> &str {
    match ext {
        "markdown" => "md",
        "htm" => "html",
        "yml" => "yaml",
        "log" | "ini" | "cfg" | "conf" => "txt",
        other => other,
    }
}

/// 读取任意常见编码的文本文件（UTF-8 / BOM / UTF-16 / GBK / GB18030 / chardetng 可识别编码）
pub fn read_text(input: &str) -> Result<String, String> {
    let raw = std::fs::read(input).map_err(|e| format!("读取文件失败：{e}"))?;
    Ok(decode_bytes(&raw))
}

/// 通用字节解码：BOM > 严格 UTF-8 > UTF-16 无 BOM 特征 > chardetng，
/// 并在检测器误判成单字节拉丁编码时按 GB18030 兜底（中文账单类 CSV 常见）
pub fn decode_bytes(raw: &[u8]) -> String {
    if raw.is_empty() {
        return String::new();
    }
    let text = if let Some(rest) = raw.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        String::from_utf8_lossy(rest).into_owned()
    } else if let Some(rest) = raw.strip_prefix(&[0xFF, 0xFE]) {
        decode_utf16(rest, true)
    } else if let Some(rest) = raw.strip_prefix(&[0xFE, 0xFF]) {
        decode_utf16(rest, false)
    } else if let Ok(s) = std::str::from_utf8(raw) {
        s.to_string()
    } else if let Some(le) = detect_utf16_endian(raw) {
        decode_utf16(raw, le)
    } else {
        let mut detector = chardetng::EncodingDetector::new();
        detector.feed(raw, true);
        let encoding = detector.guess(None, true);
        let single_byte = matches!(
            encoding.name().to_ascii_lowercase().as_str(),
            "windows-1250"
                | "windows-1251"
                | "windows-1252"
                | "windows-1253"
                | "windows-1254"
                | "windows-1255"
                | "windows-1256"
                | "windows-1257"
                | "windows-1258"
                | "iso-8859-1"
                | "iso-8859-2"
                | "iso-8859-3"
                | "iso-8859-4"
                | "iso-8859-5"
                | "iso-8859-6"
                | "iso-8859-7"
                | "iso-8859-8"
                | "iso-8859-9"
                | "iso-8859-10"
                | "iso-8859-13"
                | "iso-8859-14"
                | "iso-8859-15"
                | "iso-8859-16"
                | "ibm866"
                | "macintosh"
                | "x-mac-cyrillic"
                | "koi8-r"
                | "koi8-u"
        );
        if single_byte && has_gb_multibyte(raw) {
            let (decoded, _, _) = encoding_rs::GB18030.decode(raw);
            decoded.into_owned()
        } else {
            let (decoded, _, _) = encoding.decode(raw);
            decoded.into_owned()
        }
    };
    text.replace("\r\n", "\n")
        .replace('\r', "\n")
        .trim_start_matches('\u{feff}')
        .to_string()
}

fn decode_utf16(raw: &[u8], little_endian: bool) -> String {
    let units: Vec<u16> = raw
        .chunks_exact(2)
        .map(|chunk| {
            if little_endian {
                u16::from_le_bytes([chunk[0], chunk[1]])
            } else {
                u16::from_be_bytes([chunk[0], chunk[1]])
            }
        })
        .collect();
    String::from_utf16_lossy(&units)
}

fn detect_utf16_endian(raw: &[u8]) -> Option<bool> {
    if raw.len() < 4 {
        return None;
    }
    let half = raw.len() / 2;
    let even_zero = raw.iter().step_by(2).filter(|&&b| b == 0).count();
    let odd_zero = raw.iter().skip(1).step_by(2).filter(|&&b| b == 0).count();
    if even_zero >= 2 && even_zero * 10 >= half * 8 && odd_zero * 5 <= half {
        Some(true)
    } else if odd_zero >= 2 && odd_zero * 10 >= half * 8 && even_zero * 5 <= half {
        Some(false)
    } else {
        None
    }
}

fn has_gb_multibyte(raw: &[u8]) -> bool {
    let mut count = 0usize;
    let mut i = 0;
    while i + 1 < raw.len() {
        let b = raw[i];
        if (0x81..=0xFE).contains(&b) && (0x40..=0xFE).contains(&raw[i + 1]) && raw[i + 1] != 0x7F {
            count += 1;
            i += 2;
        } else {
            i += 1;
        }
    }
    count >= 2
}

fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn escape_html_public(text: &str) -> String {
    escape_html(text)
}

fn html_shell(body: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>转换结果</title>\n</head>\n<body>\n{body}\n</body>\n</html>"
    )
}

pub fn unescape_html(text: &str) -> String {
    let named = [
        ("&nbsp;", " "),
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&#39;", "'"),
        ("&apos;", "'"),
        ("&mdash;", "—"),
        ("&ndash;", "–"),
        ("&hellip;", "…"),
        ("&middot;", "·"),
    ];
    let mut out = text.to_string();
    for (from, to) in named {
        out = out.replace(from, to);
    }
    // 数字实体 &#123; / &#x1F600;
    let numeric = Regex::new(r"&#(x?)([0-9a-fA-F]+);").unwrap();
    out = numeric
        .replace_all(&out, |caps: &regex::Captures| {
            let radix = if &caps[1] == "x" { 16 } else { 10 };
            u32::from_str_radix(&caps[2], radix)
                .ok()
                .and_then(char::from_u32)
                .map(|c| c.to_string())
                .unwrap_or_default()
        })
        .to_string();
    out
}

fn text_to_html(content: &str) -> String {
    let body = escape_html(content).replace('\n', "<br>\n");
    html_shell(&format!("<p>{body}</p>"))
}

fn strip_script_style(content: &str) -> String {
    // regex crate 不支持反向引用，拆成两条分别替换
    let mut text = content.to_string();
    for tag in ["script", "style"] {
        let pattern =
            Regex::new(&format!(r"(?is)<{tag}[^>]*>.*?</{tag}>")).expect("脚本/样式正则合法");
        text = pattern.replace_all(&text, " ").to_string();
    }
    text
}

fn html_to_text(content: &str) -> String {
    let br = Regex::new(r"(?i)<br\s*/?>").unwrap();
    let block = Regex::new(r"(?i)</(p|div|h[1-6]|li|tr|section|article|blockquote|table|ul|ol)>")
        .unwrap();
    let tags = Regex::new(r"<[^>]+>").unwrap();
    let spaces = Regex::new(r"[ \t\u{00a0}]+").unwrap();
    let blanks = Regex::new(r"\n\s*\n\s*\n+").unwrap();

    let mut text = strip_script_style(content);
    text = br.replace_all(&text, "\n").to_string();
    text = block.replace_all(&text, "\n").to_string();
    text = tags.replace_all(&text, " ").to_string();
    text = unescape_html(&text);
    text = spaces.replace_all(&text, " ").to_string();
    text = blanks.replace_all(&text, "\n\n").to_string();
    text.split('\n')
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn html_to_md(content: &str) -> String {
    let mut text = strip_script_style(content);

    let anchor = Regex::new(r#"(?is)<a\s+[^>]*href=["']([^"']+)["'][^>]*>(.*?)</a>"#).unwrap();
    text = anchor.replace_all(&text, "[$2]($1)").to_string();
    let img = Regex::new(r#"(?is)<img\s+[^>]*src=["']([^"']+)["'][^>]*>"#).unwrap();
    text = img.replace_all(&text, "![]($1)").to_string();

    for level in (1..=6).rev() {
        let pattern = Regex::new(&format!(r"(?is)<h{level}[^>]*>(.*?)</h{level}>")).unwrap();
        let hashes = "#".repeat(level);
        text = pattern
            .replace_all(&text, format!("{hashes} $1"))
            .to_string();
    }
    for tag in ["strong", "b"] {
        let bold = Regex::new(&format!(r"(?is)<{tag}>(.*?)</{tag}>")).expect("加粗正则合法");
        text = bold.replace_all(&text, "**$1**").to_string();
    }
    for tag in ["em", "i"] {
        let em = Regex::new(&format!(r"(?is)<{tag}>(.*?)</{tag}>")).expect("斜体正则合法");
        text = em.replace_all(&text, "*$1*").to_string();
    }
    let code = Regex::new(r"(?is)<code>(.*?)</code>").unwrap();
    text = code.replace_all(&text, "`$1`").to_string();
    let li = Regex::new(r"(?i)<li[^>]*>").unwrap();
    text = li.replace_all(&text, "- ").to_string();
    let block = Regex::new(r"(?i)</?(ul|ol|li|p|div|section|article|blockquote|tr|td|th)[^>]*>")
        .unwrap();
    text = block.replace_all(&text, "\n").to_string();
    let br = Regex::new(r"(?i)<br\s*/?>").unwrap();
    text = br.replace_all(&text, "\n").to_string();
    let tags = Regex::new(r"<[^>]+>").unwrap();
    text = tags.replace_all(&text, "").to_string();
    text = unescape_html(&text);
    let spaces = Regex::new(r"[ \t\u{00a0}]+").unwrap();
    text = spaces.replace_all(&text, " ").to_string();
    let blanks = Regex::new(r"\n\s*\n\s*\n+").unwrap();
    text = blanks.replace_all(&text, "\n\n").to_string();
    text.split('\n')
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn md_to_text(content: &str) -> String {
    let heading = Regex::new(r"^\s{0,3}#{1,6}\s*").unwrap();
    let quote = Regex::new(r"^\s{0,3}>\s?").unwrap();
    let bullet = Regex::new(r"^\s{0,3}[-*+]\s+").unwrap();
    let ordered = Regex::new(r"^\s{0,3}\d+\.\s+").unwrap();
    let image = Regex::new(r"!\[([^\]]*)\]\([^)]*\)").unwrap();
    let link = Regex::new(r"\[([^\]]*)\]\([^)]*\)").unwrap();
    let bold = Regex::new(r"\*\*(.+?)\*\*").unwrap();
    let italic = Regex::new(r"\*(.+?)\*").unwrap();
    let code = Regex::new(r"`(.+?)`").unwrap();

    let mut out: Vec<String> = Vec::new();
    let mut in_code = false;
    for line in content.split('\n') {
        if line.trim_start().starts_with("```") {
            in_code = !in_code;
            continue;
        }
        if in_code {
            out.push(line.to_string());
            continue;
        }
        let mut line = heading.replace(line, "").to_string();
        line = quote.replace(&line, "").to_string();
        line = bullet.replace(&line, "· ").to_string();
        line = ordered.replace(&line, "").to_string();
        line = image.replace_all(&line, "$1").to_string();
        line = link.replace_all(&line, "$1").to_string();
        line = bold.replace_all(&line, "$1").to_string();
        line = italic.replace_all(&line, "$1").to_string();
        line = code.replace_all(&line, "$1").to_string();
        out.push(line);
    }
    out.join("\n")
}

fn inline_md(text: &str) -> String {
    let anchor = Regex::new(r#"\[([^\]]+)\]\(([^)\s]+)(?:\s+"[^"]*")?\)"#).unwrap();
    let image = Regex::new(r#"!\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)"#).unwrap();
    let bold = Regex::new(r"\*\*(.+?)\*\*").unwrap();
    let italic = Regex::new(r"\*(.+?)\*").unwrap();
    let code = Regex::new(r"`(.+?)`").unwrap();

    let mut html = escape_html(text);
    html = image.replace_all(&html, r#"<img src="$2" alt="$1">"#).to_string();
    html = anchor.replace_all(&html, r#"<a href="$2">$1</a>"#).to_string();
    html = bold.replace_all(&html, "<strong>$1</strong>").to_string();
    html = italic.replace_all(&html, "<em>$1</em>").to_string();
    html = code.replace_all(&html, "<code>$1</code>").to_string();
    html
}

fn md_to_html(content: &str) -> String {
    let heading = Regex::new(r"^(#{1,6})\s+(.*)$").unwrap();
    let bullet = Regex::new(r"^[-*+]\s+(.*)$").unwrap();
    let ordered = Regex::new(r"^\d+\.\s+(.*)$").unwrap();
    let hr = Regex::new(r"^(-{3,}|\*{3,}|_{3,})$").unwrap();

    let mut parts: Vec<String> = Vec::new();
    let mut in_code = false;
    let mut list: Option<&str> = None;

    let close_list = |parts: &mut Vec<String>, list: &mut Option<&str>| {
        if let Some(kind) = list.take() {
            parts.push(format!("</{kind}>"));
        }
    };

    for line in content.split('\n') {
        let stripped = line.trim();
        if stripped.starts_with("```") {
            close_list(&mut parts, &mut list);
            parts.push(if in_code { "</code></pre>".into() } else { "<pre><code>".into() });
            in_code = !in_code;
            continue;
        }
        if in_code {
            parts.push(escape_html(line));
            continue;
        }
        if stripped.is_empty() {
            close_list(&mut parts, &mut list);
            continue;
        }
        if hr.is_match(stripped) {
            close_list(&mut parts, &mut list);
            parts.push("<hr>".into());
            continue;
        }
        if let Some(caps) = heading.captures(stripped) {
            close_list(&mut parts, &mut list);
            let level = caps.get(1).map(|m| m.as_str().len()).unwrap_or(1);
            let content = caps.get(2).map(|m| m.as_str()).unwrap_or("");
            parts.push(format!("<h{level}>{}</h{level}>", inline_md(content.trim())));
            continue;
        }
        if let Some(rest) = stripped.strip_prefix('>') {
            close_list(&mut parts, &mut list);
            parts.push(format!("<blockquote>{}</blockquote>", inline_md(rest.trim())));
            continue;
        }
        if let Some(caps) = bullet.captures(stripped) {
            if list != Some("ul") {
                close_list(&mut parts, &mut list);
                parts.push("<ul>".into());
                list = Some("ul");
            }
            parts.push(format!(
                "<li>{}</li>",
                inline_md(caps.get(1).map(|m| m.as_str()).unwrap_or(""))
            ));
            continue;
        }
        if let Some(caps) = ordered.captures(stripped) {
            if list != Some("ol") {
                close_list(&mut parts, &mut list);
                parts.push("<ol>".into());
                list = Some("ol");
            }
            parts.push(format!(
                "<li>{}</li>",
                inline_md(caps.get(1).map(|m| m.as_str()).unwrap_or(""))
            ));
            continue;
        }
        close_list(&mut parts, &mut list);
        parts.push(format!("<p>{}</p>", inline_md(stripped)));
    }
    if in_code {
        parts.push("</code></pre>".into());
    }
    close_list(&mut parts, &mut list);
    html_shell(&parts.join("\n"))
}

fn json_to_csv(text: &str) -> Result<String, String> {
    let value: Value = serde_json::from_str(text).map_err(|e| format!("JSON 解析失败：{e}"))?;
    let rows = match value {
        Value::Array(items) => items,
        Value::Object(_) => vec![value],
        _ => return Err("JSON 不是对象数组，无法转换为 CSV".into()),
    };
    if rows.is_empty() {
        return Ok(String::new());
    }
    let mut keys: BTreeSet<String> = BTreeSet::new();
    let mut all_unique_order: Vec<String> = Vec::new();
    for row in &rows {
        if let Value::Object(map) = row {
            for key in map.keys() {
                if !keys.contains(key) {
                    keys.insert(key.clone());
                    all_unique_order.push(key.clone());
                }
            }
        }
    }
    if all_unique_order.is_empty() {
        return Err("JSON 数组里的元素不是对象，无法转换为 CSV".into());
    }
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(vec![]);
    writer
        .write_record(&all_unique_order)
        .map_err(|e| format!("写 CSV 表头失败：{e}"))?;
    for row in &rows {
        let map: Map<String, Value> = match row {
            Value::Object(map) => map.clone(),
            other => {
                let mut single = Map::new();
                single.insert("value".into(), other.clone());
                single
            }
        };
        let record: Vec<String> = all_unique_order
            .iter()
            .map(|key| match map.get(key) {
                Some(Value::String(s)) => s.clone(),
                Some(Value::Null) | None => String::new(),
                Some(other) => other.to_string(),
            })
            .collect();
        writer
            .write_record(record)
            .map_err(|e| format!("写 CSV 行失败：{e}"))?;
    }
    let bytes = writer
        .into_inner()
        .map_err(|e| format!("生成 CSV 失败：{e}"))?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

fn csv_to_json(text: &str) -> Result<String, String> {
    delimited_to_json(text, b',')
}

fn delimited_to_json(text: &str, delimiter: u8) -> Result<String, String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(delimiter)
        .has_headers(true)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|e| format!("CSV 表头解析失败：{e}"))?
        .clone();
    let mut rows: Vec<Value> = Vec::new();
    for record in reader.records() {
        let record = record.map_err(|e| format!("CSV 行解析失败：{e}"))?;
        let mut map = Map::new();
        for (index, header) in headers.iter().enumerate() {
            map.insert(
                header.to_string(),
                Value::String(record.get(index).unwrap_or("").to_string()),
            );
        }
        rows.push(Value::Object(map));
    }
    serde_json::to_string_pretty(&Value::Array(rows)).map_err(|e| format!("生成 JSON 失败：{e}"))
}

fn tsv_to_csv(text: &str) -> Result<String, String> {
    let mut reader = csv::ReaderBuilder::new()
        .delimiter(b'\t')
        .has_headers(false)
        .flexible(true)
        .from_reader(text.as_bytes());
    let mut writer = csv::WriterBuilder::new().from_writer(Vec::new());
    for record in reader.records() {
        let record = record.map_err(|e| format!("TSV 行解析失败：{e}"))?;
        writer.write_record(&record).map_err(|e| format!("写入 CSV 失败：{e}"))?;
    }
    let bytes = writer.into_inner().map_err(|e| format!("完成 CSV 失败：{e}"))?;
    String::from_utf8(bytes).map_err(|e| format!("CSV 编码异常：{e}"))
}

fn convert_content(content: &str, src: &str, dst: &str) -> Result<String, String> {
    let src = alias(src);
    let dst = alias(dst);
    if src == dst {
        return Ok(content.to_string());
    }
    match (src, dst) {
        ("txt", "md") => Ok(content.to_string()),
        ("txt", "html") => Ok(text_to_html(content)),
        ("md", "txt") => Ok(md_to_text(content)),
        ("md", "html") => Ok(md_to_html(content)),
        ("html", "txt") => Ok(html_to_text(content)),
        ("html", "md") => Ok(html_to_md(content)),
        ("json", "txt") => Ok(content.to_string()),
        ("json", "csv") => json_to_csv(content),
        ("json", "yaml") => {
            let value: Value =
                serde_json::from_str(content).map_err(|e| format!("JSON 解析失败：{e}"))?;
            serde_yaml::to_string(&value).map_err(|e| format!("生成 YAML 失败：{e}"))
        }
        ("yaml", "txt") => Ok(content.to_string()),
        ("yaml", "json") => {
            let value: Value =
                serde_yaml::from_str(content).map_err(|e| format!("YAML 解析失败：{e}"))?;
            serde_json::to_string_pretty(&value).map_err(|e| format!("生成 JSON 失败：{e}"))
        }
        ("csv", "txt") => Ok(content.to_string()),
        ("csv", "json") => csv_to_json(content),
        ("tsv", "csv") => tsv_to_csv(content),
        ("tsv", "txt") => Ok(content.to_string()),
        ("tsv", "json") => delimited_to_json(content, b'\t'),
        ("xml", "txt") => Ok(content.to_string()),
        _ => Err(format!("暂不支持 {src} → {dst} 的转换")),
    }
}

pub fn convert(
    input: &str,
    output: &Path,
    format: &str,
    progress: &mut dyn FnMut(u32, &str),
) -> Result<String, String> {
    progress(20, "正在读取文件...");
    let content = read_text(input)?;
    let src = super::formats::extension(input);
    progress(50, "正在转换格式...");
    let result = convert_content(&content, &src, format)?;

    if format == "csv" {
        // Excel 直接打开不乱码
        let mut bytes = Vec::with_capacity(result.len() + 3);
        bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
        bytes.extend_from_slice(result.as_bytes());
        std::fs::write(output, bytes).map_err(|e| format!("写入 CSV 失败：{e}"))?;
    } else {
        std::fs::write(output, result.as_bytes()).map_err(|e| format!("写入文件失败：{e}"))?;
    }
    progress(100, "转换完成");
    Ok("文本转换成功".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_roundtrip() {
        let text = html_to_text("<p>你好</p><p>世界</p>").replace('\n', "|");
        assert_eq!(text, "你好|世界");
    }

    #[test]
    fn md_headings() {
        let out = md_to_text("# 标题\n正文 **加粗**");
        assert!(out.contains("标题"));
        assert!(out.contains("加粗"));
    }

    #[test]
    fn json_csv() {
        let out = json_to_csv(r#"[{"a":1,"b":"x"},{"a":2,"b":"y"}]"#).unwrap();
        assert!(out.starts_with("a,b"));
        assert!(out.contains("1,x"));
    }

    #[test]
    fn decode_non_utf8_encodings() {
        let (gbk, _, _) = encoding_rs::GB18030.encode("姓名,金额\r\n张三,12.50\r\n李四,88.00");
        let decoded = decode_bytes(&gbk);
        assert!(decoded.contains("张三"), "GB18030 解码失败：{decoded}");
        assert!(decoded.contains("李四"));
        assert!(!decoded.contains('\r'));

        let mut bom = vec![0xEF, 0xBB, 0xBF];
        bom.extend_from_slice("姓名,金额".as_bytes());
        assert_eq!(decode_bytes(&bom), "姓名,金额");

        let mut utf16le = vec![0xFF, 0xFE];
        for unit in "姓名,金额".encode_utf16() {
            utf16le.extend_from_slice(&unit.to_le_bytes());
        }
        assert_eq!(decode_bytes(&utf16le), "姓名,金额");
    }

    #[test]
    fn gbk_csv_to_xlsx() {
        let dir = std::env::temp_dir().join(format!("fc_gbk_csv_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("支付宝账单.csv");
        let (bytes, _, _) = encoding_rs::GB18030.encode(
            "------------------------------------------------------------------------------------\n导出信息：\n姓名：黄海强\n支付宝账户：13800138000\n------------------------------------------------------------------------------------\n交易时间,交易分类,交易对方,金额\n2026-11-01 12:00:00,餐饮美食,某商户,-12.50\n",
        );
        std::fs::write(&input, &bytes).unwrap();
        let output = dir.join("支付宝账单.xlsx");
        let bins = crate::engine::binaries::Binaries::detect(None);
        let cancel = std::sync::atomic::AtomicBool::new(false);
        let mut noop = |_p: u32, _m: &str| {};
        crate::engine::convert_one(
            input.to_str().unwrap(),
            &output,
            "xlsx",
            &bins,
            &cancel,
            &mut noop,
        )
        .expect("GBK CSV → XLSX 应当成功");
        let rows = crate::engine::ooxml::read_xlsx_rows(&output).expect("生成的 xlsx 应可回读");
        let joined = rows
            .iter()
            .map(|row| row.join(","))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("黄海强"), "中文姓名丢失：{joined}");
        assert!(joined.contains("餐饮美食"), "中文表头/内容丢失：{joined}");
        assert!(joined.contains("-12.50"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
