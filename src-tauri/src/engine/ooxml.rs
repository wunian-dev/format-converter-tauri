//! 最小 OOXML 读写：不依赖 Word / Excel 即可生成与解析 docx、xlsx

use std::fs::File;
use std::io::{Read, Write};
use std::path::Path;

use regex::Regex;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

const DOCX_CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#;

const DOCX_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#;

const XLSX_CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/></Types>"#;

const XLSX_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#;

const XLSX_WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Sheet1" sheetId="1" r:id="rId1"/></sheets></workbook>"#;

const XLSX_WORKBOOK_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/></Relationships>"#;

const XLSX_STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><fonts count="1"><font><sz val="11"/><name val="Calibri"/></font></fonts><fills count="2"><fill><patternFill patternType="none"/></fill><fill><patternFill patternType="gray125"/></fill></fills><borders count="1"><border/></borders><cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs><cellXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/></cellXfs><cellStyles count="1"><cellStyle name="Normal" xfId="0" builtinId="0"/></cellStyles></styleSheet>"#;

fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn xml_unescape(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

fn deflate_options() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(CompressionMethod::Deflated)
}

pub fn write_docx(lines: &[String], output: &Path) -> Result<(), String> {
    let mut body = String::new();
    for line in lines {
        if line.trim().is_empty() {
            body.push_str("<w:p/>");
        } else {
            body.push_str(&format!(
                "<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                xml_escape(line)
            ));
        }
    }
    let document = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">\
         <w:body>{body}<w:sectPr><w:pgSz w:w=\"11906\" w:h=\"16838\"/>\
         <w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\"/></w:sectPr>\
         </w:body></w:document>"
    );

    let file = File::create(output).map_err(|e| format!("创建 DOCX 失败：{e}"))?;
    let mut zip = ZipWriter::new(file);
    for (name, content) in [
        ("[Content_Types].xml", DOCX_CONTENT_TYPES),
        ("_rels/.rels", DOCX_RELS),
        ("word/document.xml", document.as_str()),
    ] {
        zip.start_file(name, deflate_options())
            .map_err(|e| format!("写入 DOCX 结构失败：{e}"))?;
        zip.write_all(content.as_bytes())
            .map_err(|e| format!("写入 DOCX 失败：{e}"))?;
    }
    zip.finish().map_err(|e| format!("收尾 DOCX 失败：{e}"))?;
    Ok(())
}

pub fn write_xlsx(lines: &[String], output: &Path) -> Result<(), String> {
    let mut rows = String::new();
    for (index, line) in lines.iter().enumerate() {
        let row = index + 1;
        rows.push_str(&format!(
            "<row r=\"{row}\"><c r=\"A{row}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c></row>",
            xml_escape(line)
        ));
    }
    write_xlsx_sheet(&rows, output)
}

/// 直接按二维数据写入（每行多个单元格）
pub fn write_xlsx_rows(rows_in: &[Vec<String>], output: &Path) -> Result<(), String> {
    let mut rows = String::new();
    for (index, cells) in rows_in.iter().enumerate() {
        let row = index + 1;
        rows.push_str(&format!("<row r=\"{row}\">"));
        for (col, cell) in cells.iter().enumerate() {
            let column = column_name(col);
            rows.push_str(&format!(
                "<c r=\"{column}{row}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                xml_escape(cell)
            ));
        }
        rows.push_str("</row>");
    }
    write_xlsx_sheet(&rows, output)
}

fn write_xlsx_sheet(rows: &str, output: &Path) -> Result<(), String> {
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
         <worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\">\
         <sheetData>{rows}</sheetData></worksheet>"
    );
    let file = File::create(output).map_err(|e| format!("创建 XLSX 失败：{e}"))?;
    let mut zip = ZipWriter::new(file);
    for (name, content) in [
        ("[Content_Types].xml", XLSX_CONTENT_TYPES),
        ("_rels/.rels", XLSX_RELS),
        ("xl/workbook.xml", XLSX_WORKBOOK),
        ("xl/_rels/workbook.xml.rels", XLSX_WORKBOOK_RELS),
        ("xl/styles.xml", XLSX_STYLES),
        ("xl/worksheets/sheet1.xml", sheet.as_str()),
    ] {
        zip.start_file(name, deflate_options())
            .map_err(|e| format!("写入 XLSX 结构失败：{e}"))?;
        zip.write_all(content.as_bytes())
            .map_err(|e| format!("写入 XLSX 失败：{e}"))?;
    }
    zip.finish().map_err(|e| format!("收尾 XLSX 失败：{e}"))?;
    Ok(())
}

pub fn column_name(mut index: usize) -> String {
    let mut name = String::new();
    index += 1;
    while index > 0 {
        let remainder = ((index - 1) % 26) as u8;
        name.insert(0, (b'A' + remainder) as char);
        index = (index - 1) / 26;
    }
    name
}

fn read_zip_entry(path: &Path, name: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("打开文件失败：{e}"))?;
    let mut archive = ZipArchive::new(file).map_err(|e| format!("文件不是有效的 OOXML 包：{e}"))?;
    let mut entry = archive
        .by_name(name)
        .map_err(|_| format!("包内缺少 {name}"))?;
    let mut buffer = Vec::new();
    entry
        .read_to_end(&mut buffer)
        .map_err(|e| format!("读取 {name} 失败：{e}"))?;
    // 少数旧版 Office 导出的 XML 声明了非 UTF-8 编码，统一走编码探测
    Ok(super::text_conv::decode_bytes(&buffer))
}

/// docx → 纯文本行
pub fn read_docx_lines(path: &Path) -> Result<Vec<String>, String> {
    let xml = read_zip_entry(path, "word/document.xml")?;
    let paragraph = Regex::new(r"(?is)<w:p[ >].*?</w:p>|<w:p/>").unwrap();
    let run_text = Regex::new(r"(?is)<w:t[^>]*>(.*?)</w:t>").unwrap();
    let tab = Regex::new(r"(?i)<w:tab\s*/>").unwrap();
    let br = Regex::new(r"(?i)<w:br\s*/>").unwrap();

    let mut lines = Vec::new();
    for cap in paragraph.find_iter(&xml) {
        let block = cap.as_str();
        let mut line = String::new();
        for text in run_text.captures_iter(block) {
            line.push_str(&xml_unescape(&text[1]));
        }
        line = tab.replace_all(&line, "\t").to_string();
        line = br.replace_all(&line, "\n").to_string();
        lines.push(line);
    }
    if lines.is_empty() {
        // 少数文档没有 w:p 包裹，退化为全文提取
        let mut text = String::new();
        for text_cap in run_text.captures_iter(&xml) {
            text.push_str(&xml_unescape(&text_cap[1]));
        }
        if !text.is_empty() {
            lines.push(text);
        }
    }
    Ok(lines)
}

/// xlsx → 二维单元格数据（优先第一个工作表）
pub fn read_xlsx_rows(path: &Path) -> Result<Vec<Vec<String>>, String> {
    let shared: Vec<String> = read_zip_entry(path, "xl/sharedStrings.xml")
        .map(|xml| {
            let item = Regex::new(r"(?is)<si>(.*?)</si>").unwrap();
            let text = Regex::new(r"(?is)<t[^>]*>(.*?)</t>").unwrap();
            item.captures_iter(&xml)
                .map(|cap| {
                    text.captures_iter(&cap[1])
                        .map(|t| xml_unescape(&t[1]))
                        .collect::<String>()
                })
                .collect()
        })
        .unwrap_or_default();

    let sheet_xml = read_zip_entry(path, "xl/worksheets/sheet1.xml")?;
    let row_re = Regex::new(r"(?is)<row[^>]*>(.*?)</row>").unwrap();
    let cell_re = Regex::new(r#"(?is)<c([^>]*)>(.*?)</c>"#).unwrap();
    let value_re = Regex::new(r"(?is)<v>(.*?)</v>").unwrap();
    let inline_re = Regex::new(r"(?is)<t[^>]*>(.*?)</t>").unwrap();

    let mut rows: Vec<Vec<String>> = Vec::new();
    for row_cap in row_re.captures_iter(&sheet_xml) {
        let mut cells: Vec<String> = Vec::new();
        let row_body = &row_cap[1];
        for cell_cap in cell_re.captures_iter(row_body) {
            let attrs = &cell_cap[1];
            let body = &cell_cap[2];
            let kind = Regex::new(r#"t="([^"]+)""#)
                .unwrap()
                .captures(attrs)
                .map(|c| c[1].to_string())
                .unwrap_or_default();
            let value = if kind == "s" {
                value_re
                    .captures(body)
                    .and_then(|c| c[1].trim().parse::<usize>().ok())
                    .and_then(|index| shared.get(index).cloned())
                    .unwrap_or_default()
            } else if kind == "inlineStr" {
                inline_re
                    .captures(body)
                    .map(|c| xml_unescape(&c[1]))
                    .unwrap_or_default()
            } else {
                value_re
                    .captures(body)
                    .map(|c| xml_unescape(c[1].trim()))
                    .unwrap_or_default()
            };
            cells.push(value);
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    Ok(rows)
}

pub fn rows_to_csv(rows: &[Vec<String>]) -> String {
    let mut writer = csv::WriterBuilder::new()
        .has_headers(false)
        .from_writer(vec![]);
    for row in rows {
        let _ = writer.write_record(row);
    }
    let bytes = writer.into_inner().unwrap_or_default();
    String::from_utf8_lossy(&bytes).to_string()
}
