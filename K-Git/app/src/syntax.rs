//! 差分の構文の色分け。1 行ずつ、字句に分けるだけの簡単なもの（複数行にまたがる コメントや文字列は扱わない）。

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    Plain,
    Keyword,
    Control,
    Type,
    Func,
    Str,
    Num,
    Comment,
    Preproc,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Lang {
    None,
    C,
    Rust,
    Script,
    Python,
    Json,
    Shell,
    Markup,
}

fn lang_of(ext: &str) -> Lang {
    match ext {
        "c" | "h" | "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" | "inl" | "ixx" | "cppm" | "cs" | "hlsl" | "hlsli" | "fx" | "glsl" | "java" | "go" => Lang::C,
        "rs" => Lang::Rust,
        "js" | "mjs" | "ts" | "tsx" | "jsx" => Lang::Script,
        "py" => Lang::Python,
        "json" => Lang::Json,
        "sh" | "ps1" | "bat" | "cmd" | "yml" | "yaml" | "toml" | "ini" | "cmake" => Lang::Shell,
        "xml" | "xaml" | "html" | "htm" | "csproj" | "vcxproj" | "props" | "svg" => Lang::Markup,
        _ => Lang::None,
    }
}

const CONTROL: &[&str] = &[
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "return", "goto", "try", "catch", "throw", "co_await", "co_return", "co_yield", "match", "loop", "await", "yield", "finally", "in", "foreach",
];
const KEYWORD: &[&str] = &[
    "const", "constexpr", "consteval", "constinit", "static", "inline", "virtual", "override", "final", "explicit", "extern", "volatile", "mutable", "namespace", "using", "typedef", "struct", "class", "enum", "union", "template", "typename", "public", "private", "protected", "new", "delete", "this", "operator", "friend", "noexcept", "nullptr", "true", "false", "sizeof", "auto", "decltype", "static_assert", "concept", "requires", "module", "import", "export",
    "fn", "let", "mut", "pub", "impl", "trait", "mod", "use", "crate", "self", "Self", "where", "as", "ref", "move", "dyn", "unsafe", "async", "type", "var", "function", "def", "lambda", "from", "with", "pass", "None", "True", "False", "null", "undefined", "interface", "extends", "implements", "readonly", "get", "set", "internal", "sealed", "abstract", "partial", "string", "base", "is", "not", "and", "or",
];
const TYPES: &[&str] = &[
    "int", "long", "short", "char", "bool", "float", "double", "void", "unsigned", "signed", "size_t", "wchar_t", "char8_t", "char16_t", "char32_t", "int8_t", "int16_t", "int32_t", "int64_t", "uint8_t", "uint16_t", "uint32_t", "uint64_t", "uint", "byte", "u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64", "f32", "f64", "usize", "isize", "str", "String", "Vec", "Option", "Result", "Box", "float2", "float3", "float4", "float4x4", "matrix", "object", "decimal",
];

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_'
}

/// 1 行を、色の種類つきの断片に分ける。
pub fn highlight(ext: &str, line: &str) -> Vec<(String, Tok)> {
    let lang = lang_of(ext);
    if lang == Lang::None || line.trim().is_empty() {
        return vec![(line.to_string(), Tok::Plain)];
    }
    let cs: Vec<char> = line.chars().collect();
    let mut out: Vec<(String, Tok)> = Vec::new();
    let mut push = |s: String, t: Tok| {
        if s.is_empty() {
            return;
        }
        if let Some(last) = out.last_mut() {
            if last.1 == t {
                last.0.push_str(&s);
                return;
            }
        }
        out.push((s, t));
    };
    let trimmed = line.trim_start();
    if matches!(lang, Lang::C) && trimmed.starts_with('#') {
        // #include <...> などは、行全体を前処理の色にする（行の途中の // は コメント）
        let ind = line.len() - trimmed.len();
        push(line[..ind].to_string(), Tok::Plain);
        let rest = &line[ind..];
        match rest.find("//") {
            Some(p) => {
                push(rest[..p].to_string(), Tok::Preproc);
                push(rest[p..].to_string(), Tok::Comment);
            }
            None => push(rest.to_string(), Tok::Preproc),
        }
        return out;
    }
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let rest_starts = |p: &str| cs[i..].iter().take(p.chars().count()).collect::<String>() == p;
        let line_comment = match lang {
            Lang::C | Lang::Rust | Lang::Script => rest_starts("//"),
            Lang::Python | Lang::Shell => c == '#',
            _ => false,
        };
        if line_comment {
            push(cs[i..].iter().collect(), Tok::Comment);
            break;
        }
        if matches!(lang, Lang::C | Lang::Rust | Lang::Script) && rest_starts("/*") {
            let mut j = i + 2;
            while j + 1 < cs.len() && !(cs[j] == '*' && cs[j + 1] == '/') {
                j += 1;
            }
            let end = if j + 1 < cs.len() { j + 2 } else { cs.len() };
            push(cs[i..end].iter().collect(), Tok::Comment);
            i = end;
            continue;
        }
        if matches!(lang, Lang::Markup) && rest_starts("<!--") {
            push(cs[i..].iter().collect(), Tok::Comment);
            break;
        }
        if c == '"' || c == '\'' || (c == '`' && lang == Lang::Script) {
            // Rust の ライフタイム（'a）は、文字列にしない
            if c == '\'' && lang == Lang::Rust && cs.get(i + 2) != Some(&'\'') && cs.get(i + 1).is_some_and(|x| is_ident_start(*x)) {
                push(c.to_string(), Tok::Plain);
                i += 1;
                continue;
            }
            let mut j = i + 1;
            while j < cs.len() && cs[j] != c {
                if cs[j] == '\\' {
                    j += 1;
                }
                j += 1;
            }
            let end = (j + 1).min(cs.len());
            push(cs[i..end].iter().collect(), Tok::Str);
            i = end;
            continue;
        }
        if c.is_ascii_digit() {
            let mut j = i;
            while j < cs.len() && (cs[j].is_ascii_alphanumeric() || cs[j] == '.' || cs[j] == '_' || cs[j] == '\'') {
                j += 1;
            }
            push(cs[i..j].iter().collect(), Tok::Num);
            i = j;
            continue;
        }
        if is_ident_start(c) {
            let mut j = i;
            while j < cs.len() && (cs[j].is_alphanumeric() || cs[j] == '_') {
                j += 1;
            }
            let w: String = cs[i..j].iter().collect();
            let mut k = j;
            while k < cs.len() && cs[k] == ' ' {
                k += 1;
            }
            let call = cs.get(k) == Some(&'(');
            let tok = if lang == Lang::Json || lang == Lang::Markup {
                if lang == Lang::Json && matches!(w.as_str(), "true" | "false" | "null") { Tok::Keyword } else { Tok::Plain }
            } else if CONTROL.contains(&w.as_str()) {
                Tok::Control
            } else if KEYWORD.contains(&w.as_str()) {
                Tok::Keyword
            } else if TYPES.contains(&w.as_str()) || (w.chars().next().is_some_and(|f| f.is_uppercase()) && !call && w.chars().any(|x| x.is_lowercase())) {
                Tok::Type
            } else if call {
                Tok::Func
            } else {
                Tok::Plain
            };
            push(w, tok);
            i = j;
            continue;
        }
        push(c.to_string(), Tok::Plain);
        i += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cpp_line_is_split() {
        let v = highlight("cpp", "  return foo(1, \"a\"); // x");
        let kinds: Vec<Tok> = v.iter().map(|x| x.1).collect();
        assert!(kinds.contains(&Tok::Control));
        assert!(kinds.contains(&Tok::Func));
        assert!(kinds.contains(&Tok::Num));
        assert!(kinds.contains(&Tok::Str));
        assert_eq!(v.last().unwrap().1, Tok::Comment);
        let joined: String = v.iter().map(|x| x.0.as_str()).collect();
        assert_eq!(joined, "  return foo(1, \"a\"); // x");
    }

    #[test]
    fn include_is_preproc_and_unknown_is_plain() {
        assert_eq!(highlight("h", "#include <a>")[0].1, Tok::Preproc);
        assert_eq!(highlight("txt", "int x")[0].1, Tok::Plain);
    }
}
