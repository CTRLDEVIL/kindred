use std::sync::LazyLock;

use regex::Regex;

use crate::source::{in_src, normalized, read_lines, read_text, rust_files, src_parts};

const ITEM_LOOKAHEAD_WINDOW: usize = 256;

static LINT_ATTR_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*#!?\[\s*(allow|expect)\(").unwrap());
static VISIBILITY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^pub(\s*\([^)]*\))?\s*").unwrap());
static ITEM_HEAD_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"^(?:(?:unsafe|async|default|extern\s+"\s*")\s+)*(mod|use|const|static|fn|struct|enum|union|trait|type|impl|macro_rules!|extern\s+crate)"#,
    )
    .unwrap()
});
static NAME_AFTER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([A-Za-z_]\w*)").unwrap());
static PLUGIN_IMPL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^impl\s*(?:<[^>]*>\s*)?(?:[\w:]*::)?Plugin\s+for\s+([A-Za-z_]\w*)").unwrap()
});
static SEMICOLON_ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?:pub(?:\s*\([^)]*\))?\s+)?(const|static|use|type)\b(.*)").unwrap()
});
static CONST_FN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s+(?:unsafe\s+|async\s+)*fn\b").unwrap());
static FN_AFTER_CONST_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*(unsafe\s+|async\s+)*fn\b").unwrap());
static CONST_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:const|static)\s+(?:mut\s+)?([A-Za-z_]\w*)\s*:")
        .unwrap()
});
static SCREAMING_SNAKE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*$").unwrap());

pub fn run(paths: &[String]) -> Result<Vec<String>, String> {
    let files = rust_files(paths)?;
    let mut violations = check_top_level_directories(&files);
    for path in &files {
        if let Some(violation) = check_module_file_name(path) {
            violations.push(violation);
        }
        let text = read_text(path)?;
        let lines = read_lines(path)?;
        violations.extend(check_lint_attrs(path, &lines));
        violations.extend(check_constant_names(path, &lines));
        if is_module_root(path) {
            violations.extend(check_module_root(path, &text));
        }
    }
    Ok(violations)
}

fn without_extension(path: &str) -> String {
    let normal = normalized(path);
    normal[..normal.len() - ".rs".len()].to_owned()
}

fn is_bin_root(path: &str) -> bool {
    let Some(parts) = src_parts(path) else {
        return false;
    };
    if parts == ["src", "main.rs"] {
        return true;
    }
    if parts.len() == 3 && parts[..2] == ["src", "bin"] {
        return true;
    }
    parts.len() == 4 && parts[..2] == ["src", "bin"] && parts[3] == "main.rs"
}

fn is_module_root(path: &str) -> bool {
    let Some(parts) = src_parts(path) else {
        return false;
    };
    if parts.len() == 2 || is_bin_root(path) {
        return true;
    }
    std::path::Path::new(&without_extension(path)).is_dir()
}

fn check_module_file_name(path: &str) -> Option<String> {
    let normal = normalized(path);
    let parts: Vec<&str> = normal.split('/').collect();
    if parts.last() != Some(&"mod.rs") {
        return None;
    }
    if parts.len() == 3 && parts[0] == "tests" {
        return None;
    }
    if parts.len() == 5 && parts[0] == "crates" && parts[2] == "tests" {
        return None;
    }
    Some(format!(
        "{path}: `mod.rs` is not used here; name the file after its module (`foo.rs` beside `foo/`)"
    ))
}

fn check_lint_attrs(path: &str, lines: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !LINT_ATTR_RE.is_match(line) {
            continue;
        }
        let mut attr = line.clone();
        let mut j = i;
        while attr.matches('(').count() > attr.matches(')').count() && j + 1 < lines.len() {
            j += 1;
            attr.push_str(&lines[j]);
        }
        if attr.contains("reason") {
            continue;
        }
        if !in_src(path) && attr.contains("//") {
            continue;
        }
        violations.push(format!(
            "{path}:{}: lint attribute without `reason = \"...\"`",
            i + 1
        ));
    }
    violations
}

fn check_constant_names(path: &str, lines: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(captures) = CONST_NAME_RE.captures(line) else {
            continue;
        };
        let name = &captures[1];
        if name != "_" && !SCREAMING_SNAKE_RE.is_match(name) {
            violations.push(format!(
                "{path}:{}: constant `{name}` is not SCREAMING_SNAKE_CASE",
                i + 1
            ));
        }
    }
    violations
}

fn blank_out(segment: &[char]) -> Vec<char> {
    segment
        .iter()
        .map(|&c| if c == '\n' { '\n' } else { ' ' })
        .collect()
}

fn raw_string_end(chars: &[char], start: usize) -> Option<(usize, usize)> {
    let mut i = start;
    if i < chars.len() && (chars[i] == 'b' || chars[i] == 'c') {
        i += 1;
    }
    if i >= chars.len() || chars[i] != 'r' {
        return None;
    }
    i += 1;
    let hashes_start = i;
    while i < chars.len() && chars[i] == '#' {
        i += 1;
    }
    if i < chars.len() && chars[i] == '"' {
        return Some((i - hashes_start, i + 1));
    }
    None
}

fn char_literal_end(chars: &[char], start: usize) -> Option<usize> {
    let rest = &chars[start..];
    if rest.len() < 3 || rest[0] != '\'' {
        return None;
    }
    if rest[1] == '\\' {
        if rest.len() >= 4 && rest[2] == 'u' && rest[3] == '{' {
            let mut j = 4;
            while j < rest.len() && rest[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j > 4 && j + 1 < rest.len() && rest[j] == '}' && rest[j + 1] == '\'' {
                return Some(start + j + 2);
            }
        }
        if rest.len() >= 4 && rest[3] == '\'' {
            return Some(start + 4);
        }
        return None;
    }
    if rest[1] != '\'' && rest[2] == '\'' {
        return Some(start + 3);
    }
    None
}

fn find_from(chars: &[char], needle: &[char], from: usize) -> Option<usize> {
    if from > chars.len() {
        return None;
    }
    chars[from..]
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|p| p + from)
}

fn starts_with_at(chars: &[char], at: usize, text: &str) -> bool {
    let needle: Vec<char> = text.chars().collect();
    chars.len() >= at + needle.len() && chars[at..at + needle.len()] == needle[..]
}

fn strip_comments_and_literals(text: &str) -> Vec<char> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();
    let mut out: Vec<char> = Vec::with_capacity(n);
    let mut i = 0;
    while i < n {
        let c = chars[i];
        let prev_is_word = i > 0 && (chars[i - 1].is_alphanumeric() || chars[i - 1] == '_');
        if starts_with_at(&chars, i, "//") {
            let end = chars[i..]
                .iter()
                .position(|&x| x == '\n')
                .map_or(n, |p| p + i);
            out.extend(blank_out(&chars[i..end]));
            i = end;
        } else if starts_with_at(&chars, i, "/*") {
            let mut depth = 0;
            let mut j = i;
            while j < n {
                if starts_with_at(&chars, j, "/*") {
                    depth += 1;
                    j += 2;
                } else if starts_with_at(&chars, j, "*/") {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    j += 1;
                }
            }
            let j = j.min(n);
            out.extend(blank_out(&chars[i..j]));
            i = j;
        } else if let Some((hashes, after_quote)) =
            raw_string_end(&chars, i).filter(|_| !prev_is_word)
        {
            let mut closing = vec!['"'];
            closing.extend(std::iter::repeat_n('#', hashes));
            let end = find_from(&chars, &closing, after_quote).map_or(n, |p| p + closing.len());
            out.extend(blank_out(&chars[i..end]));
            i = end;
        } else if c == '"' {
            let mut j = i + 1;
            while j < n && chars[j] != '"' {
                j += if chars[j] == '\\' { 2 } else { 1 };
            }
            let end = (j + 1).min(n);
            out.extend(blank_out(&chars[i..end]));
            i = j + 1;
        } else if let Some(end) = (c == '\'').then(|| char_literal_end(&chars, i)).flatten() {
            out.extend(blank_out(&chars[i..end]));
            i = end;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn skip_attribute(chars: &[char], i: usize) -> usize {
    let Some(open) = chars[i..].iter().position(|&c| c == '[').map(|p| p + i) else {
        return chars.len() + 1;
    };
    let mut depth = 0;
    for (j, &c) in chars.iter().enumerate().skip(open) {
        if c == '[' {
            depth += 1;
        } else if c == ']' {
            depth -= 1;
            if depth == 0 {
                return j + 1;
            }
        }
    }
    chars.len()
}

fn ends_at_semicolon(chars: &[char], start: usize) -> bool {
    let window: String = chars[start..chars.len().min(start + ITEM_LOOKAHEAD_WINDOW)]
        .iter()
        .collect();
    let Some(captures) = SEMICOLON_ITEM_RE.captures(&window) else {
        return false;
    };
    let keyword = &captures[1];
    let rest = &captures[2];
    !(keyword == "const" && CONST_FN_RE.is_match(rest))
}

fn top_level_items(chars: &[char]) -> Vec<(usize, String)> {
    let mut items = Vec::new();
    let n = chars.len();
    let mut i = 0;
    while i < n {
        if chars[i].is_whitespace() {
            i += 1;
            continue;
        }
        if chars[i] == '#' {
            i = skip_attribute(chars, i);
            continue;
        }
        let start = i;
        let mut depth: i32 = 0;
        let mut braced = false;
        let semicolon_item = ends_at_semicolon(chars, start);
        while i < n {
            let ch = chars[i];
            if "([{".contains(ch) {
                depth += 1;
                braced = braced || (ch == '{' && depth == 1);
            } else if ")]}".contains(ch) {
                depth -= 1;
                if depth == 0 && ch == '}' && braced && !semicolon_item {
                    i += 1;
                    break;
                }
            } else if ch == ';' && depth == 0 {
                i += 1;
                break;
            }
            i += 1;
        }
        let end = i.min(n);
        let line = chars[..start].iter().filter(|&&c| c == '\n').count() + 1;
        let head: String = chars[start..end].iter().collect();
        items.push((line, head.split_whitespace().collect::<Vec<_>>().join(" ")));
    }
    items
}

fn strip_visibility(head: &str) -> String {
    VISIBILITY_RE.replace(head, "").into_owned()
}

fn classify(head: &str) -> (String, String) {
    let head = strip_visibility(head);
    let Some(found) = ITEM_HEAD_RE.captures(&head) else {
        return ("?".to_owned(), head.chars().take(40).collect());
    };
    let whole = found.get(0).unwrap();
    let keyword_match = found.get(1).unwrap();
    let next_is_word = head[whole.end()..]
        .chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_');
    if next_is_word {
        return ("?".to_owned(), head.chars().take(40).collect());
    }
    let mut keyword = keyword_match
        .as_str()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let mut rest = &head[whole.end()..];
    if keyword == "const" && FN_AFTER_CONST_RE.is_match(rest) {
        keyword = "fn".to_owned();
        rest = &rest[rest.find("fn").unwrap() + 2..];
    }
    let name = NAME_AFTER_RE
        .captures(rest)
        .map_or(String::new(), |m| m[1].to_owned());
    if keyword == "mod" && head.contains('{') {
        keyword = "inline mod".to_owned();
    }
    (keyword, name)
}

fn check_module_root(path: &str, text: &str) -> Vec<String> {
    let mut violations = Vec::new();
    let items = top_level_items(&strip_comments_and_literals(text));
    let mut plugin_types = Vec::new();
    for (_, head) in &items {
        if let Some(captures) = PLUGIN_IMPL_RE.captures(&strip_visibility(head)) {
            plugin_types.push(captures[1].to_owned());
        }
    }
    let bin_root = is_bin_root(path);
    for (line, head) in &items {
        let (keyword, name) = classify(head);
        let allowed = matches!(keyword.as_str(), "use" | "extern crate" | "mod" | "const")
            || (keyword == "fn" && (name == "plugin" || (bin_root && name == "main")))
            || (keyword == "impl" && PLUGIN_IMPL_RE.is_match(&strip_visibility(head)))
            || (keyword == "struct" && plugin_types.contains(&name));
        if allowed {
            continue;
        }
        violations.push(format!(
            "{path}:{line}: module root holds `{keyword} {name}`; a root holds only `mod`, `use`, \
             `const` and its plugin, so move it to a leaf under {}/",
            without_extension(path)
        ));
    }
    violations
}

fn check_top_level_directories(files: &[String]) -> Vec<String> {
    let mut violations = Vec::new();
    for path in files {
        let Some(parts) = src_parts(path) else {
            continue;
        };
        if parts.len() != 2 || parts[1] == "lib.rs" || parts[1] == "main.rs" {
            continue;
        }
        if !std::path::Path::new(&without_extension(path)).is_dir() {
            violations.push(format!(
                "{path}: a top-level module is a directory; add {}/ and move the code into leaf files there",
                without_extension(path)
            ));
        }
    }
    violations
}
