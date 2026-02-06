//! Convert RenderedDocument to String output (plain or ANSI)

use crate::types::{RenderedBlock, RenderedDocument, StyledLine};

/// Render a document to a plain string (no ANSI codes)
pub fn render_to_plain_string(doc: &RenderedDocument) -> String {
    let mut output = String::new();
    let mut first = true;

    for block in &doc.blocks {
        if !first {
            output.push('\n');
        }
        first = false;
        render_block_plain(&mut output, block);
    }

    // Render footnotes
    if !doc.footnotes.is_empty() {
        output.push_str("\n\n───\n");
        for (name, blocks) in &doc.footnotes {
            output.push_str(&format!("[^{}]: ", name));
            for block in blocks {
                render_block_plain(&mut output, block);
            }
            output.push('\n');
        }
    }

    output
}

/// Render a document to a string with ANSI color codes
pub fn render_to_ansi_string(doc: &RenderedDocument) -> String {
    let mut output = String::new();
    let mut first = true;

    for block in &doc.blocks {
        if !first {
            output.push('\n');
        }
        first = false;
        render_block_ansi(&mut output, block);
    }

    // Render footnotes
    if !doc.footnotes.is_empty() {
        output.push_str("\n\n───\n");
        for (name, blocks) in &doc.footnotes {
            output.push_str(&format!("\x1b[34m[^{}]\x1b[0m: ", name));
            for block in blocks {
                render_block_ansi(&mut output, block);
            }
            output.push('\n');
        }
    }

    output
}

fn render_block_plain(output: &mut String, block: &RenderedBlock) {
    match block {
        RenderedBlock::Lines(lines) => {
            for line in lines {
                render_line_plain(output, line);
                output.push('\n');
            }
        }
        RenderedBlock::Grid { lines } => {
            for line in lines {
                output.push_str(line);
                output.push('\n');
            }
        }
        RenderedBlock::Collapsible {
            summary,
            body,
            expanded: _,
        } => {
            // Always expanded in string mode
            output.push_str("▼ ");
            for seg in summary {
                output.push_str(&seg.text);
            }
            output.push('\n');
            for block in body {
                render_block_plain(output, block);
            }
        }
        RenderedBlock::Image { alt, url } => {
            output.push_str(&format!("[Image: {}]({})\n", alt, url));
        }
        RenderedBlock::Blank => {
            output.push('\n');
        }
    }
}

fn render_line_plain(output: &mut String, line: &StyledLine) {
    // Add indent
    for _ in 0..line.indent {
        output.push(' ');
    }
    for seg in &line.segments {
        output.push_str(&seg.text);
    }
}

fn render_block_ansi(output: &mut String, block: &RenderedBlock) {
    match block {
        RenderedBlock::Lines(lines) => {
            for line in lines {
                render_line_ansi(output, line);
                output.push('\n');
            }
        }
        RenderedBlock::Grid { lines } => {
            for line in lines {
                output.push_str(line);
                output.push('\n');
            }
        }
        RenderedBlock::Collapsible {
            summary,
            body,
            expanded: _,
        } => {
            output.push_str("\x1b[1m▼ ");
            for seg in summary {
                render_segment_ansi(output, seg);
            }
            output.push_str("\x1b[0m\n");
            for block in body {
                render_block_ansi(output, block);
            }
        }
        RenderedBlock::Image { alt, url } => {
            output.push_str(&format!(
                "\x1b[34m[Image: {}]\x1b[0m({})\n",
                alt, url
            ));
        }
        RenderedBlock::Blank => {
            output.push('\n');
        }
    }
}

fn render_line_ansi(output: &mut String, line: &StyledLine) {
    for _ in 0..line.indent {
        output.push(' ');
    }
    for seg in &line.segments {
        render_segment_ansi(output, seg);
    }
}

fn render_segment_ansi(output: &mut String, seg: &crate::types::StyledSegment) {
    let style = &seg.style;
    let mut codes = Vec::new();

    if style.bold {
        codes.push("1");
    }
    if style.italic {
        codes.push("3");
    }
    if style.underline {
        codes.push("4");
    }
    if style.strikethrough {
        codes.push("9");
    }

    if let Some(fg) = &style.fg {
        if let Some(code) = color_to_ansi_fg(fg) {
            codes.push(code);
        }
    }

    if !codes.is_empty() {
        output.push_str(&format!("\x1b[{}m", codes.join(";")));
        output.push_str(&seg.text);
        output.push_str("\x1b[0m");
    } else {
        output.push_str(&seg.text);
    }
}

fn color_to_ansi_fg(color: &ratatui::style::Color) -> Option<&'static str> {
    use ratatui::style::Color;
    match color {
        Color::Black => Some("30"),
        Color::Red => Some("31"),
        Color::Green => Some("32"),
        Color::Yellow => Some("33"),
        Color::Blue => Some("34"),
        Color::Magenta => Some("35"),
        Color::Cyan => Some("36"),
        Color::Gray => Some("37"),
        Color::DarkGray => Some("90"),
        Color::LightRed => Some("91"),
        Color::LightGreen => Some("92"),
        Color::LightYellow => Some("93"),
        Color::LightBlue => Some("94"),
        Color::LightMagenta => Some("95"),
        Color::LightCyan => Some("96"),
        Color::White => Some("97"),
        _ => None,
    }
}
