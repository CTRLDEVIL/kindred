use std::collections::HashMap;
use std::sync::LazyLock;

use regex::Regex;

use crate::source::{brace_delta, in_src, read_lines, rust_files};

const MAX_HEADER_LINES: usize = 2;
const MAX_BLOCK_LINES: usize = 3;
const MIN_SWARM_MEMBERS: usize = 3;
const MAX_RESTATING_WORDS: usize = 6;
const MAX_SHORT_DOC_WORDS: usize = 6;
const WORD_PREFIX_CHARS: usize = 4;
const MAX_RESTATING_CLAUSE_WORDS: usize = 14;
const RESTATING_COVERAGE: f64 = 0.6;
const RANK_NAMES: [&str; 5] = ["use/mod", "const/static", "types", "impls", "free fns"];
const STRIPPED_PUNCTUATION: &[char] = &[
    ',', '.', ';', ':', '(', ')', '`', '\'', '"', '[', ']', '!', '?', '*',
];
const STOPWORDS: [&str; 49] = [
    "a", "an", "the", "how", "what", "is", "are", "of", "to", "in", "on", "for", "its", "this",
    "it", "that", "which", "and", "or", "be", "by", "as", "at", "with", "from", "one", "each",
    "every", "any", "all", "if", "when", "whether", "has", "have", "not", "into", "their", "them",
    "set", "get", "gets", "sets", "returns", "current", "value", "given", "used", "s",
];

static LICENSE_NOTICE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"MIT License\. Copyright \(c\)").unwrap());
static COMMENT_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*//").unwrap());
static HEADER_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*//!").unwrap());
static DOC_COMMENT_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*///(?:[^/]|$)").unwrap());
static CONST_DECL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(pub(\([^)]*\))?\s+)?(const|static)\s+([A-Z_][A-Z0-9_]*)\s*:").unwrap()
});
static PRIVATE_FN_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*((const|async|unsafe)\s+)*fn\s+\w+").unwrap());
static TRAIT_BLOCK_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(pub(\([^)]*\))?\s+)?(unsafe\s+)?(trait\b|impl\b.*\bfor\b)").unwrap()
});
static ATTRIBUTE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*#").unwrap());
static ITEM_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^(pub(\([^)]*\))?\s+)?((const|async|unsafe)\s+)*(?P<keyword>use|mod|const|static|struct|enum|trait|type|impl|fn)\b",
    )
    .unwrap()
});
static TYPE_NAME_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^\s*(pub(\([^)]*\))?\s+)?(struct|enum)\s+(?P<name>[A-Za-z_]\w*)").unwrap()
});
static CONST_TYPE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r":\s*(.+?)\s*=").unwrap());
static DECL_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe)\s+)*(?:(?:fn|struct|enum|trait|type|const|static|mod)\s+)?(?P<name>[A-Za-z_]\w*)\s*(?P<next>[:({<=;,]|$)",
    )
    .unwrap()
});
static FIELD_TYPE_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r":\s*(?:&(?:'\w+\s+)?(?:mut\s+)?)?(?P<type>[A-Za-z_][\w:]*)").unwrap()
});
static AGGREGATE_OPEN_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<indent>\s*)(pub(\([^)]*\))?\s+)?(enum|struct)\s+(?P<name>\w+)[^;(]*\{\s*$")
        .unwrap()
});
static MEMBER_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(pub(\([^)]*\))?\s+)?[A-Za-z_]\w*").unwrap());
static SENTENCE_BREAK_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[.;:!?]\s+\S|\s-\s").unwrap());
static CAMEL_BOUNDARY_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"([a-z0-9])([A-Z])").unwrap());
static COMMENT_PREFIX_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\s*//[/!]?").unwrap());

type Violation = (usize, String);

pub fn run(paths: &[String]) -> Result<Vec<String>, String> {
    let mut problems = Vec::new();
    for path in rust_files(paths)? {
        let lines = read_lines(&path)?;
        for (line_no, message) in check_file(&path, &lines) {
            problems.push(format!("{path}:{line_no}: {message}"));
        }
    }
    Ok(problems)
}

fn check_file(path: &str, lines: &[String]) -> Vec<Violation> {
    let src = in_src(path);
    let mut violations = check_const_comments(lines);
    violations.extend(check_private_fn_comments(lines));
    violations.extend(check_item_order(lines, src));
    if src {
        violations.extend(check_header(lines));
        violations.extend(check_block_length(lines));
        violations.extend(check_em_dashes(lines));
        violations.extend(check_restating(lines));
        violations.extend(check_swarms(lines));
    }
    violations.sort();
    violations
}

fn comment_body(line: &str) -> String {
    COMMENT_PREFIX_RE.replace(line, "").trim().to_owned()
}

fn check_const_comments(lines: &[String]) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if !COMMENT_RE.is_match(line) || (i > 0 && COMMENT_RE.is_match(&lines[i - 1])) {
            continue;
        }
        let mut j = i + 1;
        while j < lines.len() && COMMENT_RE.is_match(&lines[j]) {
            j += 1;
        }
        if j < lines.len() && CONST_DECL_RE.is_match(&lines[j]) {
            violations.push((
                i + 1,
                format!(
                    "comment above a const/static; rename it instead: {}",
                    lines[j].trim()
                ),
            ));
        }
    }
    violations
}

fn check_private_fn_comments(lines: &[String]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut block_is_trait: Vec<bool> = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let in_trait = block_is_trait.last().copied().unwrap_or(false);
        if !in_trait && PRIVATE_FN_RE.is_match(line) {
            let mut j = i as isize - 1;
            while j >= 0 && ATTRIBUTE_RE.is_match(&lines[j as usize]) {
                j -= 1;
            }
            if j >= 0 && COMMENT_RE.is_match(&lines[j as usize]) {
                violations.push((
                    j as usize + 1,
                    format!(
                        "comment above a private fn; rename it, or comment inside the body: {}",
                        line.trim()
                    ),
                ));
            }
        }
        if !COMMENT_RE.is_match(line) {
            let is_trait = TRAIT_BLOCK_RE.is_match(line);
            let delta = brace_delta(line);
            for _ in 0..delta.max(0) {
                block_is_trait.push(is_trait);
            }
            for _ in 0..(-delta).max(0) {
                block_is_trait.pop();
            }
        }
    }
    violations
}

fn local_type_names(lines: &[String]) -> Vec<String> {
    let mut names = Vec::new();
    let mut depth = 0;
    for line in lines {
        if depth == 0
            && let Some(captures) = TYPE_NAME_RE.captures(line)
        {
            names.push(captures["name"].to_owned());
        }
        depth += brace_delta(line);
    }
    names
}

fn is_instance_of_local_type(line: &str, local_types: &[String]) -> bool {
    let Some(type_match) = CONST_TYPE_RE.captures(line) else {
        return false;
    };
    let type_text = &type_match[1];
    let mut words = Vec::new();
    let mut current = String::new();
    for c in type_text.chars() {
        if c.is_alphanumeric() || c == '_' {
            current.push(c);
        } else if !current.is_empty() {
            words.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        words.push(current);
    }
    words.iter().any(|word| {
        word.chars().next().is_some_and(|c| !c.is_ascii_digit()) && local_types.contains(word)
    })
}

fn item_ranks(src: bool) -> HashMap<&'static str, usize> {
    let mut ranks = HashMap::from([
        ("use", 0),
        ("mod", 0),
        ("const", 1),
        ("static", 1),
        ("struct", 2),
        ("enum", 2),
        ("trait", 2),
        ("type", 2),
    ]);
    if src {
        ranks.insert("impl", 3);
        ranks.insert("fn", 4);
    }
    ranks
}

fn check_item_order(lines: &[String], src: bool) -> Vec<Violation> {
    let ranks = item_ranks(src);
    let max_rank = ranks.values().copied().max().unwrap_or(0);
    let mut violations = Vec::new();
    let local_types = local_type_names(lines);
    let mut depth = 0;
    let mut max_rank_seen: Option<usize> = None;
    for (index, line) in lines.iter().enumerate() {
        let current_depth = depth;
        depth += brace_delta(line);
        if current_depth != 0 {
            continue;
        }
        let Some(captures) = ITEM_RE.captures(line) else {
            continue;
        };
        let keyword = &captures["keyword"];
        let Some(&rank) = ranks.get(keyword) else {
            continue;
        };
        if let Some(seen) = max_rank_seen.filter(|&seen| rank < seen) {
            if matches!(keyword, "const" | "static")
                && is_instance_of_local_type(line, &local_types)
            {
                continue;
            }
            violations.push((
                index + 1,
                format!(
                    "`{keyword}` after {}; order is {}",
                    RANK_NAMES[seen],
                    RANK_NAMES[..=max_rank].join(", then ")
                ),
            ));
        }
        max_rank_seen = Some(max_rank_seen.map_or(rank, |seen| seen.max(rank)));
    }
    violations
}

fn check_header(lines: &[String]) -> Vec<Violation> {
    let header: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| HEADER_RE.is_match(l))
        .map(|(i, _)| i)
        .collect();
    if header.len() <= MAX_HEADER_LINES {
        return Vec::new();
    }
    vec![(
        header[0] + 1,
        format!(
            "module header is {} lines; at most {MAX_HEADER_LINES}, or none (move the why to the docs)",
            header.len()
        ),
    )]
}

fn check_block_length(lines: &[String]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !COMMENT_RE.is_match(&lines[i]) || HEADER_RE.is_match(&lines[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && COMMENT_RE.is_match(&lines[j]) && !HEADER_RE.is_match(&lines[j]) {
            j += 1;
        }
        if j - i > MAX_BLOCK_LINES && !LICENSE_NOTICE_RE.is_match(&lines[i..j].join("\n")) {
            violations.push((
                i + 1,
                format!(
                    "comment block is {} lines; at most {MAX_BLOCK_LINES}",
                    j - i
                ),
            ));
        }
        i = j;
    }
    violations
}

fn check_em_dashes(lines: &[String]) -> Vec<Violation> {
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.find("//").is_some_and(|at| line[at..].contains('—')))
        .map(|(i, _)| (i + 1, "em dash in a comment".to_owned()))
        .collect()
}

fn identifier_words(identifier: &str) -> Vec<String> {
    let snake = CAMEL_BOUNDARY_RE
        .replace_all(identifier, "${1}_${2}")
        .to_lowercase();
    snake
        .split('_')
        .filter(|word| !word.is_empty() && !STOPWORDS.contains(word))
        .map(str::to_owned)
        .collect()
}

fn content_words(text: &str) -> Vec<String> {
    text.to_lowercase()
        .replace(['_', '-'], " ")
        .split_whitespace()
        .map(|word| word.trim_matches(STRIPPED_PUNCTUATION).to_owned())
        .filter(|word| !word.is_empty() && !STOPWORDS.contains(&word.as_str()))
        .collect()
}

fn same_word(a: &str, b: &str) -> bool {
    let (a_chars, b_chars): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    if a_chars.len() < WORD_PREFIX_CHARS || b_chars.len() < WORD_PREFIX_CHARS {
        return a == b;
    }
    a_chars[..WORD_PREFIX_CHARS] == b_chars[..WORD_PREFIX_CHARS]
}

fn opens_by_restating(name_words: &[String], text: &str) -> bool {
    let first_clause_end = text.find(['.', '-', ',', ';', ':']).unwrap_or(text.len());
    let first_clause = content_words(&text[..first_clause_end]);
    if name_words.len() < 2
        || first_clause.is_empty()
        || first_clause.len() > MAX_RESTATING_CLAUSE_WORDS
    {
        return false;
    }
    name_words
        .iter()
        .all(|n| first_clause.iter().any(|t| same_word(n, t)))
}

fn only_restates(name_words: &[String], type_words: &[String], text: &str) -> bool {
    let words = content_words(text);
    if name_words.is_empty() || words.is_empty() || words.len() > MAX_RESTATING_WORDS {
        return false;
    }
    if SENTENCE_BREAK_RE.is_match(text.trim()) {
        return false;
    }
    let known: Vec<&String> = name_words.iter().chain(type_words.iter()).collect();
    let covered = words
        .iter()
        .filter(|w| known.iter().any(|k| same_word(w, k)))
        .count();
    let names_all_present = name_words
        .iter()
        .all(|n| words.iter().any(|w| same_word(n, w)));
    names_all_present && covered as f64 / words.len() as f64 >= RESTATING_COVERAGE
}

fn check_restating(lines: &[String]) -> Vec<Violation> {
    let mut violations = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if !DOC_COMMENT_RE.is_match(&lines[i]) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < lines.len() && DOC_COMMENT_RE.is_match(&lines[j]) {
            j += 1;
        }
        let mut k = j;
        while k < lines.len() && lines[k].trim().starts_with("#[") {
            k += 1;
        }
        if k < lines.len()
            && let Some(decl) = DECL_RE.captures(&lines[k])
        {
            let identifier = &decl["name"];
            let text = lines[i..j]
                .iter()
                .map(|l| comment_body(l))
                .collect::<Vec<_>>()
                .join(" ");
            let is_field = &decl["next"] == ":" && !CONST_DECL_RE.is_match(&lines[k]);
            let type_words = if is_field {
                FIELD_TYPE_RE.captures(&lines[k]).map_or(Vec::new(), |m| {
                    identifier_words(m["type"].rsplit("::").next().unwrap_or(""))
                })
            } else {
                Vec::new()
            };
            let name_words = identifier_words(identifier);
            if (is_field && opens_by_restating(&name_words, &text))
                || only_restates(&name_words, &type_words, &text)
            {
                violations.push((
                    i + 1,
                    format!(
                        "doc comment restates `{identifier}`; delete it, or rename so it can go"
                    ),
                ));
            }
        }
        i = j;
    }
    violations
}

fn is_gpu_layout(lines: &[String], index: usize) -> bool {
    let mut j = index as isize - 1;
    while j >= 0
        && (lines[j as usize].trim().starts_with("#[")
            || DOC_COMMENT_RE.is_match(&lines[j as usize]))
    {
        if lines[j as usize].contains("ShaderType") {
            return true;
        }
        j -= 1;
    }
    false
}

fn leading_whitespace(line: &str) -> usize {
    line.chars().count() - line.trim_start().chars().count()
}

fn check_swarms(lines: &[String]) -> Vec<Violation> {
    let mut violations = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(opened) = AGGREGATE_OPEN_RE.captures(line) else {
            continue;
        };
        if is_gpu_layout(lines, i) {
            continue;
        }
        let indent = opened["indent"].chars().count();
        let (mut members, mut documented, mut substantial) = (0usize, 0usize, 0usize);
        let mut depth: i32 = 0;
        let mut doc_lines: Vec<String> = Vec::new();
        for inner in &lines[i + 1..] {
            let stripped = inner.trim();
            if stripped.starts_with('}') && leading_whitespace(inner) == indent {
                break;
            }
            if depth == 0 {
                if DOC_COMMENT_RE.is_match(inner) {
                    doc_lines.push(comment_body(inner));
                    continue;
                }
                if stripped.is_empty() || stripped.starts_with("#[") || stripped.starts_with("//") {
                    continue;
                }
                if MEMBER_RE.is_match(stripped) {
                    members += 1;
                    documented += usize::from(!doc_lines.is_empty());
                    let words = doc_lines.join(" ").split_whitespace().count();
                    substantial += usize::from(doc_lines.len() > 1 || words > MAX_SHORT_DOC_WORDS);
                }
                doc_lines.clear();
            }
            let opens = stripped.matches('{').count() + stripped.matches('(').count();
            let closes = stripped.matches('}').count() + stripped.matches(')').count();
            depth = (depth + opens as i32 - closes as i32).max(0);
        }
        if members >= MIN_SWARM_MEMBERS && documented == members && substantial >= MIN_SWARM_MEMBERS
        {
            violations.push((
                i + 1,
                format!(
                    "every member of `{}` carries a doc comment; names carry the meaning, so keep only the ones that explain something a name cannot",
                    &opened["name"]
                ),
            ));
        }
    }
    violations
}
