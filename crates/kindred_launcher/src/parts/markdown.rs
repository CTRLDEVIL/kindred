use eframe::egui::text::LayoutJob;
use eframe::egui::{FontId, RichText, Sense, Stroke, TextFormat, Ui, pos2, vec2};
use kindred_ui_style::{BODY_FONT_SIZE_PX, CAPS_FONT_SIZE_PX};

use crate::palette::{ground, hairline, hairline_strong, ink, ink_muted, sand};
use crate::parts::{label_job, paint_square};
use crate::style::{CAPS_LETTER_SPACING_EM, body_font, strong_family};

const NO_CHANGES_TEXT: &str = "No listed changes";
const BULLET_PREFIXES: [&str; 3] = ["- ", "* ", "\u{2022} "];
const HEADING_1_SIZE_PX: f32 = 18.0;
const CODE_FONT_SIZE_PX: f32 = 13.0;
const HEADING_TOP_GAP_PX: f32 = 12.0;
const HEADING_TO_RULE_GAP_PX: f32 = 4.0;
const HEADING_BOTTOM_GAP_PX: f32 = 6.0;
const LINE_GAP_PX: f32 = 5.0;
const PARAGRAPH_GAP_PX: f32 = 8.0;
const RULE_GAP_PX: f32 = 10.0;
const BULLET_GUTTER_PX: f32 = 14.0;
const BULLET_SQUARE_PX: f32 = 4.0;
const BULLET_CENTER_Y_PX: f32 = BODY_FONT_SIZE_PX * 0.6;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MarkdownBlock {
    Heading { level: u8, text: String },
    Bullet { text: String },
    Paragraph { text: String },
    Rule,
    Space,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InlineSpan {
    Plain(String),
    Bold(String),
    Italic(String),
    Code(String),
}

pub fn parse_markdown_blocks(text: &str) -> Vec<MarkdownBlock> {
    let mut blocks: Vec<MarkdownBlock> = Vec::new();
    for raw_line in text.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            if !blocks.is_empty() && !matches!(blocks.last(), Some(MarkdownBlock::Space)) {
                blocks.push(MarkdownBlock::Space);
            }
            continue;
        }
        if is_horizontal_rule(trimmed) {
            blocks.push(MarkdownBlock::Rule);
        } else if let Some((level, heading)) = parse_heading(trimmed) {
            blocks.push(MarkdownBlock::Heading {
                level,
                text: heading,
            });
        } else if let Some(body) = strip_bullet_prefix(trimmed) {
            let body = body.trim();
            if !body.is_empty() {
                blocks.push(MarkdownBlock::Bullet {
                    text: body.to_owned(),
                });
            }
        } else {
            blocks.push(MarkdownBlock::Paragraph {
                text: trimmed.to_owned(),
            });
        }
    }
    while matches!(blocks.last(), Some(MarkdownBlock::Space)) {
        blocks.pop();
    }
    blocks
}

pub fn parse_inline_markdown(text: &str) -> Vec<InlineSpan> {
    let mut spans = Vec::new();
    let mut plain = String::new();
    let mut pos = 0;

    while pos < text.len() {
        let rest = &text[pos..];
        if let Some(after) = rest.strip_prefix('`')
            && let Some(end) = after.find('`')
            && end > 0
        {
            flush_plain(&mut spans, &mut plain);
            spans.push(InlineSpan::Code(after[..end].to_owned()));
            pos += 1 + end + 1;
            continue;
        }
        if let Some(after) = rest.strip_prefix("**")
            && let Some(end) = find_closing_marker(after, "**")
        {
            flush_plain(&mut spans, &mut plain);
            spans.push(InlineSpan::Bold(after[..end].to_owned()));
            pos += 2 + end + 2;
            continue;
        }
        if let Some(after) = rest.strip_prefix('*')
            && !after.starts_with('*')
            && let Some(end) = find_closing_single_star(after)
        {
            flush_plain(&mut spans, &mut plain);
            spans.push(InlineSpan::Italic(after[..end].to_owned()));
            pos += 1 + end + 1;
            continue;
        }
        if rest.starts_with('_')
            && can_open_underscore(text, pos)
            && let Some(end) = find_closing_underscore(&rest[1..])
        {
            flush_plain(&mut spans, &mut plain);
            spans.push(InlineSpan::Italic(rest[1..1 + end].to_owned()));
            pos += 1 + end + 1;
            continue;
        }
        let Some(ch) = rest.chars().next() else {
            break;
        };
        plain.push(ch);
        pos += ch.len_utf8();
    }
    flush_plain(&mut spans, &mut plain);
    spans
}

pub fn inline_layout_job(text: &str) -> LayoutJob {
    let mut job = LayoutJob::default();
    for span in parse_inline_markdown(text) {
        match span {
            InlineSpan::Plain(s) => job.append(
                &s,
                0.0,
                TextFormat {
                    font_id: body_font(),
                    color: ink(),
                    ..TextFormat::default()
                },
            ),
            InlineSpan::Bold(s) => job.append(
                &s,
                0.0,
                TextFormat {
                    font_id: FontId::new(BODY_FONT_SIZE_PX, strong_family()),
                    color: ink(),
                    ..TextFormat::default()
                },
            ),
            InlineSpan::Italic(s) => job.append(
                &s,
                0.0,
                TextFormat {
                    font_id: body_font(),
                    color: ink(),
                    italics: true,
                    ..TextFormat::default()
                },
            ),
            InlineSpan::Code(s) => job.append(
                &s,
                0.0,
                TextFormat {
                    font_id: FontId::monospace(CODE_FONT_SIZE_PX),
                    color: sand(),
                    background: ground(),
                    ..TextFormat::default()
                },
            ),
        }
    }
    job
}

pub fn draw_markdown(ui: &mut Ui, text: &str) {
    ui.spacing_mut().item_spacing.y = 0.0;
    let blocks = parse_markdown_blocks(text);
    if blocks.is_empty() {
        ui.label(
            RichText::new(NO_CHANGES_TEXT)
                .font(body_font())
                .color(ink_muted()),
        );
        return;
    }
    let mut prev_was_space = true;
    for (index, block) in blocks.iter().enumerate() {
        match block {
            MarkdownBlock::Space => {
                if !prev_was_space {
                    ui.add_space(PARAGRAPH_GAP_PX);
                    prev_was_space = true;
                }
            }
            MarkdownBlock::Rule => {
                if index > 0 && !prev_was_space {
                    ui.add_space(RULE_GAP_PX);
                }
                draw_rule(ui, hairline());
                ui.add_space(RULE_GAP_PX);
                prev_was_space = true;
            }
            MarkdownBlock::Heading { level, text } => {
                if index > 0 && !prev_was_space {
                    ui.add_space(HEADING_TOP_GAP_PX);
                }
                draw_heading(ui, *level, text);
                ui.add_space(HEADING_BOTTOM_GAP_PX);
                prev_was_space = true;
            }
            MarkdownBlock::Bullet { text } => {
                if index > 0 && !prev_was_space {
                    ui.add_space(LINE_GAP_PX);
                }
                draw_bullet(ui, text);
                prev_was_space = false;
            }
            MarkdownBlock::Paragraph { text } => {
                if index > 0 && !prev_was_space {
                    ui.add_space(LINE_GAP_PX);
                }
                ui.label(inline_layout_job(text));
                prev_was_space = false;
            }
        }
    }
}

pub(super) fn draw_markdown_heading(ui: &mut Ui, level: u8, heading: &str) {
    draw_heading(ui, level, heading);
}

pub(super) fn draw_horizontal_rule(ui: &mut Ui) {
    draw_rule(ui, hairline());
}

fn draw_heading(ui: &mut Ui, level: u8, heading: &str) {
    match level {
        1 => {
            let font = FontId::new(HEADING_1_SIZE_PX, strong_family());
            ui.label(RichText::new(heading).font(font).color(ink()));
            ui.add_space(HEADING_TO_RULE_GAP_PX);
            draw_rule(ui, hairline_strong());
        }
        2 => {
            let font = FontId::new(CAPS_FONT_SIZE_PX, strong_family());
            ui.label(label_job(heading, font, ink(), CAPS_LETTER_SPACING_EM));
            ui.add_space(HEADING_TO_RULE_GAP_PX);
            draw_rule(ui, hairline());
        }
        _ => {
            let font = FontId::new(BODY_FONT_SIZE_PX, strong_family());
            ui.label(RichText::new(heading).font(font).color(ink()));
        }
    }
}

fn draw_rule(ui: &mut Ui, color: eframe::egui::Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, color));
}

fn draw_bullet(ui: &mut Ui, text: &str) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (gutter, _) =
            ui.allocate_exact_size(vec2(BULLET_GUTTER_PX, BODY_FONT_SIZE_PX), Sense::hover());
        paint_square(
            ui.painter(),
            pos2(
                gutter.left() + BULLET_SQUARE_PX / 2.0,
                gutter.top() + BULLET_CENTER_Y_PX,
            ),
            BULLET_SQUARE_PX,
            ink_muted(),
        );
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            ui.label(inline_layout_job(text));
        });
    });
}

fn is_horizontal_rule(line: &str) -> bool {
    let mut marker = None;
    let mut count = 0usize;
    for ch in line.chars() {
        if ch.is_whitespace() {
            continue;
        }
        if ch != '-' && ch != '*' {
            return false;
        }
        match marker {
            None => marker = Some(ch),
            Some(prev) if prev != ch => return false,
            Some(_) => {}
        }
        count += 1;
    }
    count >= 3
}

fn parse_heading(line: &str) -> Option<(u8, String)> {
    let hashes = line.bytes().take_while(|b| *b == b'#').count();
    if hashes == 0 {
        return None;
    }
    let after = &line[hashes..];
    if !after.starts_with(char::is_whitespace) {
        return None;
    }
    let text = after.trim();
    if text.is_empty() {
        return None;
    }
    Some((hashes.min(3) as u8, text.to_owned()))
}

fn strip_bullet_prefix(line: &str) -> Option<&str> {
    BULLET_PREFIXES
        .iter()
        .find_map(|prefix| line.strip_prefix(prefix))
}

fn flush_plain(spans: &mut Vec<InlineSpan>, plain: &mut String) {
    if !plain.is_empty() {
        spans.push(InlineSpan::Plain(std::mem::take(plain)));
    }
}

fn find_closing_marker(text: &str, marker: &str) -> Option<usize> {
    let end = text.find(marker)?;
    (end > 0).then_some(end)
}

fn find_closing_single_star(text: &str) -> Option<usize> {
    let mut pos = 0;
    while pos < text.len() {
        let idx = text[pos..].find('*')?;
        let at = pos + idx;
        if at == 0 {
            return None;
        }
        let next = text[at + 1..].chars().next();
        if next == Some('*') {
            pos = at + 2;
            continue;
        }
        return Some(at);
    }
    None
}

fn is_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn can_open_underscore(text: &str, pos: usize) -> bool {
    match text[..pos].chars().next_back() {
        Some(prev) => !is_word_char(prev),
        None => true,
    }
}

fn find_closing_underscore(after: &str) -> Option<usize> {
    let mut pos = 0;
    while pos < after.len() {
        let idx = after[pos..].find('_')?;
        let at = pos + idx;
        if at == 0 {
            return None;
        }
        let next = after[at + 1..].chars().next();
        if next.is_some_and(is_word_char) {
            pos = at + 1;
            continue;
        }
        return Some(at);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_headings_bullets_rules_and_paragraph_spacing() {
        let input = "# Title\n\n## Section\n- First item\n* Second item\n\u{2022} Third item\n\n---\n\n### Subheading\nLine one\nLine two\n\n***\n\n#### Clamped";
        assert_eq!(
            parse_markdown_blocks(input),
            vec![
                MarkdownBlock::Heading {
                    level: 1,
                    text: "Title".to_owned(),
                },
                MarkdownBlock::Space,
                MarkdownBlock::Heading {
                    level: 2,
                    text: "Section".to_owned(),
                },
                MarkdownBlock::Bullet {
                    text: "First item".to_owned(),
                },
                MarkdownBlock::Bullet {
                    text: "Second item".to_owned(),
                },
                MarkdownBlock::Bullet {
                    text: "Third item".to_owned(),
                },
                MarkdownBlock::Space,
                MarkdownBlock::Rule,
                MarkdownBlock::Space,
                MarkdownBlock::Heading {
                    level: 3,
                    text: "Subheading".to_owned(),
                },
                MarkdownBlock::Paragraph {
                    text: "Line one".to_owned(),
                },
                MarkdownBlock::Paragraph {
                    text: "Line two".to_owned(),
                },
                MarkdownBlock::Space,
                MarkdownBlock::Rule,
                MarkdownBlock::Space,
                MarkdownBlock::Heading {
                    level: 3,
                    text: "Clamped".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn parses_empty_and_whitespace_input_as_empty() {
        assert!(parse_markdown_blocks("").is_empty());
        assert!(parse_markdown_blocks("   \n\n\t  ").is_empty());
        assert!(parse_inline_markdown("").is_empty());
    }

    #[test]
    fn collapses_repeated_blank_lines_and_ignores_heading_without_space() {
        let input = "\n\n#hashtag\n\n\n\nPlain line\n\n";
        assert_eq!(
            parse_markdown_blocks(input),
            vec![
                MarkdownBlock::Paragraph {
                    text: "#hashtag".to_owned(),
                },
                MarkdownBlock::Space,
                MarkdownBlock::Paragraph {
                    text: "Plain line".to_owned(),
                },
            ]
        );
    }

    #[test]
    fn parses_bold_italic_code_and_mixed_lines() {
        let line = "Fixed **crash** in *audio* and _video_ via `foo_bar` (**done**).";
        assert_eq!(
            parse_inline_markdown(line),
            vec![
                InlineSpan::Plain("Fixed ".to_owned()),
                InlineSpan::Bold("crash".to_owned()),
                InlineSpan::Plain(" in ".to_owned()),
                InlineSpan::Italic("audio".to_owned()),
                InlineSpan::Plain(" and ".to_owned()),
                InlineSpan::Italic("video".to_owned()),
                InlineSpan::Plain(" via ".to_owned()),
                InlineSpan::Code("foo_bar".to_owned()),
                InlineSpan::Plain(" (".to_owned()),
                InlineSpan::Bold("done".to_owned()),
                InlineSpan::Plain(").".to_owned()),
            ]
        );
    }

    #[test]
    fn preserves_snake_case_and_code_contents_literally() {
        assert_eq!(
            parse_inline_markdown("Set APP_CACHE_MODE=1 and `**raw** _text_`"),
            vec![
                InlineSpan::Plain("Set APP_CACHE_MODE=1 and ".to_owned()),
                InlineSpan::Code("**raw** _text_".to_owned()),
            ]
        );
    }

    #[test]
    fn preserves_unmatched_and_empty_markers_literally() {
        for sample in [
            "*unmatched",
            "**unmatched",
            "_unmatched",
            "`unmatched",
            "empty ** `` __ markers",
            "a * b * c",
            "caf\u{00e9} **r\u{00e9}sum\u{00e9}** \u{2605}",
        ] {
            let parsed = parse_inline_markdown(sample);
            let roundtrip: String = parsed
                .iter()
                .map(|span| match span {
                    InlineSpan::Plain(s)
                    | InlineSpan::Bold(s)
                    | InlineSpan::Italic(s)
                    | InlineSpan::Code(s) => s.as_str(),
                })
                .collect();
            assert!(!parsed.is_empty(), "non-empty output for {sample}");
            if sample.contains("unmatched") || sample.contains("empty") {
                assert_eq!(roundtrip, sample, "{sample}");
            }
        }
        assert_eq!(
            parse_inline_markdown("a * b * c"),
            vec![
                InlineSpan::Plain("a ".to_owned()),
                InlineSpan::Italic(" b ".to_owned()),
                InlineSpan::Plain(" c".to_owned()),
            ]
        );
        assert_eq!(
            parse_inline_markdown("**unmatched"),
            vec![InlineSpan::Plain("**unmatched".to_owned())]
        );
    }
}
