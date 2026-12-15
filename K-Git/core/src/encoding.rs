//! リポジトリの文字コード・改行をそろえる（`apply` が false なら、書き込まずに数えるだけ）。
use std::path::Path;

#[derive(Debug, Clone)]
pub struct EncOptions {
    /// false: UTF-8（BOM なし）、true: UTF-8（BOM あり。非 ASCII を含むファイルだけ）
    pub bom: bool,
    pub eol: Eol,
    /// 対象の拡張子（小文字、ドットなし）
    pub exts: Vec<String>,
    pub editorconfig: bool,
    pub gitattributes: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eol {
    Crlf,
    Lf,
    Keep,
}

impl Default for EncOptions {
    fn default() -> Self {
        Self { bom: false, eol: Eol::Crlf, exts: default_exts(), editorconfig: true, gitattributes: false }
    }
}

#[derive(Debug, Clone, Default)]
pub struct EncReport {
    pub scanned: usize,
    pub changed: usize,
    pub from_sjis: usize,
    pub from_utf16: usize,
    pub bom_added: usize,
    pub bom_removed: usize,
    pub skipped_binary: usize,
    pub skipped_unknown: usize,
    pub skipped_declared: usize,
    pub failed: usize,
    pub samples: Vec<String>,
    pub notes: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Utf8,
    Utf8Bom,
    Utf16,
    Sjis,
    Binary,
    Unknown,
}

pub fn default_exts() -> Vec<String> {
    "c cc cpp cxx h hh hpp hxx inl ixx cppm hlsl hlsli fx fxh glsl cs py ps1 sh cmake md txt json yml yaml xml html css js ts ini toml csv sln vcxproj filters props targets def iss svg"
        .split(' ')
        .map(String::from)
        .collect()
}

/// 中身を UTF-8（BOM なし）にして返す。失敗したら、見分けた種類だけ返す。
pub fn decode(b: &[u8]) -> Result<(Kind, String), Kind> {
    if let Some(r) = b.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return std::str::from_utf8(r).map(|s| (Kind::Utf8Bom, s.to_string())).map_err(|_| Kind::Unknown);
    }
    if b.len() >= 2 && ((b[0] == 0xFF && b[1] == 0xFE) || (b[0] == 0xFE && b[1] == 0xFF)) {
        let le = b[0] == 0xFF;
        let w: Vec<u16> = b[2..]
            .chunks_exact(2)
            .map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) })
            .collect();
        return Ok((Kind::Utf16, String::from_utf16_lossy(&w)));
    }
    if b.contains(&0) {
        return Err(Kind::Binary);
    }
    if let Ok(s) = std::str::from_utf8(b) {
        return Ok((Kind::Utf8, s.to_string()));
    }
    // Shift_JIS（CP932）として確かに読めたかを確かめる: 置換文字や私用領域が混ざる、
    // 書き戻して元のバイト列に戻らない、ものは判定しない
    let (s, _, bad) = encoding_rs::SHIFT_JIS.decode(b);
    if bad || s.chars().any(|c| c == '\u{FFFD}' || ('\u{E000}'..='\u{F8FF}').contains(&c)) {
        return Err(Kind::Unknown);
    }
    let (back, _, unmappable) = encoding_rs::SHIFT_JIS.encode(&s);
    if unmappable || back.as_ref() != b {
        return Err(Kind::Unknown);
    }
    Ok((Kind::Sjis, s.into_owned()))
}

pub fn normalize_eol(s: &str, eol: Eol) -> String {
    if eol == Eol::Keep {
        return s.to_string();
    }
    let nl = if eol == Eol::Crlf { "\r\n" } else { "\n" };
    let mut o = String::with_capacity(s.len() + s.len() / 16);
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '\r' => {
                if it.peek() == Some(&'\n') {
                    it.next();
                }
                o += nl;
            }
            '\n' => o += nl,
            c => o.push(c),
        }
    }
    o
}

/// xml / svg / html などは先頭に文字コードの宣言がある。変換すると宣言と中身が食い違うので飛ばす。
fn has_declaration(path: &str, bytes: &[u8]) -> bool {
    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if !["xml", "svg", "html", "htm", "xaml", "csproj", "vcxproj", "filters", "props", "targets"].contains(&ext.as_str()) {
        return false;
    }
    let head = String::from_utf8_lossy(&bytes[..bytes.len().min(512)]).to_ascii_lowercase();
    if let Some(p) = head.find("encoding=") {
        return !head[p + 9..].chars().take(12).collect::<String>().contains("utf-8");
    }
    head.contains("charset=") && !head.contains("charset=utf-8")
}

fn want_ext(path: &str, exts: &[String]) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    match name.rfind('.') {
        Some(i) => exts.iter().any(|e| *e == name[i + 1..].to_ascii_lowercase()),
        None => false,
    }
}

fn write_atomic(p: &Path, data: &[u8]) -> bool {
    let tmp = p.with_extension("kgit.tmp");
    std::fs::write(&tmp, data).is_ok() && std::fs::rename(&tmp, p).is_ok()
}

/// `files` は、リポジトリからの相対パス（/ 区切り）。
pub fn convert_files(repo: &Path, files: &[String], o: &EncOptions, apply: bool) -> EncReport {
    let mut r = EncReport::default();
    for f in files {
        if !want_ext(f, &o.exts) {
            continue;
        }
        let full = repo.join(f);
        let Ok(bytes) = std::fs::read(&full) else {
            r.failed += 1;
            continue;
        };
        if bytes.len() > 8 * 1024 * 1024 {
            continue;
        }
        r.scanned += 1;
        if has_declaration(f, &bytes) {
            r.skipped_declared += 1;
            continue;
        }
        let (kind, text) = match decode(&bytes) {
            Ok(v) => v,
            Err(Kind::Binary) => {
                r.skipped_binary += 1;
                continue;
            }
            Err(_) => {
                r.skipped_unknown += 1;
                continue;
            }
        };
        let mut out = normalize_eol(&text, o.eol).into_bytes();
        let bom = o.bom && !out.is_ascii();
        if bom {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend(out);
            out = v;
        }
        if out == bytes {
            continue;
        }
        r.changed += 1;
        match kind {
            Kind::Sjis => r.from_sjis += 1,
            Kind::Utf16 => r.from_utf16 += 1,
            _ => {}
        }
        if bom && kind != Kind::Utf8Bom {
            r.bom_added += 1;
        }
        if !bom && kind == Kind::Utf8Bom {
            r.bom_removed += 1;
        }
        if r.samples.len() < 15 {
            r.samples.push(f.clone());
        }
        if apply && !write_atomic(&full, &out) {
            r.failed += 1;
            r.changed -= 1;
        }
    }
    if apply {
        let mut make = |name: &str, body: String| {
            let p = repo.join(name);
            if p.exists() {
                r.notes += &format!("{name} はすでにあるので、そのままにしました。\n");
            } else if write_atomic(&p, body.as_bytes()) {
                r.notes += &format!("{name} を作りました。\n");
            } else {
                r.notes += &format!("{name} を作れませんでした。\n");
            }
        };
        let crlf = |s: String| if o.eol == Eol::Lf { s } else { s.replace('\n', "\r\n") };
        if o.editorconfig {
            make(
                ".editorconfig",
                crlf(format!(
                    "root = true\n\n[*]\ncharset = {}\nend_of_line = {}\ninsert_final_newline = true\nindent_style = space\nindent_size = 2\n\n[*.md]\ntrim_trailing_whitespace = false\n\n[*.{{bat,cmd}}]\nend_of_line = crlf\n\n[*.sh]\nend_of_line = lf\n",
                    if o.bom { "utf-8-bom" } else { "utf-8" },
                    if o.eol == Eol::Lf { "lf" } else { "crlf" }
                )),
            );
        }
        if o.gitattributes {
            make(
                ".gitattributes",
                crlf(format!(
                    "* text=auto eol={}\n*.sh text eol=lf\n*.bat text eol=crlf\n*.png binary\n*.jpg binary\n*.zip binary\n",
                    if o.eol == Eol::Lf { "lf" } else { "crlf" }
                )),
            );
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_kinds() {
        assert_eq!(decode("あ".as_bytes()).unwrap().0, Kind::Utf8);
        let (sj, _, _) = encoding_rs::SHIFT_JIS.encode("日本語のテキスト");
        let (k, t) = decode(&sj).unwrap();
        assert_eq!((k, t.as_str()), (Kind::Sjis, "日本語のテキスト"));
        assert_eq!(decode(&[0xFF, 0xFE, 0x42, 0x30]).unwrap(), (Kind::Utf16, "あ".to_string()));
        assert_eq!(decode(&[1, 0, 2]).unwrap_err(), Kind::Binary);
    }

    #[test]
    fn eol() {
        assert_eq!(normalize_eol("a\nb\r\nc\rd", Eol::Crlf), "a\r\nb\r\nc\r\nd");
        assert_eq!(normalize_eol("a\r\nb", Eol::Lf), "a\nb");
    }

    #[test]
    fn declared_xml_is_skipped() {
        assert!(has_declaration("a.xml", b"<?xml version=\"1.0\" encoding=\"shift_jis\"?>"));
        assert!(!has_declaration("a.xml", b"<?xml version=\"1.0\" encoding=\"utf-8\"?>"));
    }
}
