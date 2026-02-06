//! AST walker — converts comrak AST into RenderedDocument

use comrak::nodes::{AstNode, NodeCode, NodeValue};

use crate::blocks;
use crate::inline;
use crate::options::RenderOptions;
use crate::types::{RenderedBlock, RenderedDocument, SegmentStyle, StyledLine};

/// Walk the entire document and produce rendered blocks
pub fn walk_document<'a>(root: &'a AstNode<'a>, options: &RenderOptions) -> RenderedDocument {
    let mut doc = RenderedDocument::new();

    for child in root.children() {
        if let Some(block) = walk_block(child, options, 0) {
            doc.blocks.push(block);
        }
    }

    // Collect footnotes
    collect_footnotes(root, options, &mut doc);

    doc
}

/// Walk a block-level node
pub fn walk_block<'a>(
    node: &'a AstNode<'a>,
    options: &RenderOptions,
    depth: usize,
) -> Option<RenderedBlock> {
    let ast = node.data.borrow();
    match &ast.value {
        NodeValue::Paragraph => {
            let mut line = StyledLine::new();
            drop(ast);
            walk_inlines(node, &mut line, &SegmentStyle::default(), options);
            Some(RenderedBlock::Lines(wrap_line(line, options.width)))
        }
        NodeValue::Heading(heading) => {
            let level = heading.level;
            drop(ast);
            Some(blocks::heading::render_heading(node, level, options))
        }
        NodeValue::CodeBlock(cb) => {
            let info = cb.info.clone();
            let literal = cb.literal.clone();
            drop(ast);
            Some(blocks::code::render_code_block(&info, &literal, options))
        }
        NodeValue::List(list) => {
            let list_type = list.list_type;
            let start = list.start;
            let tight = list.tight;
            drop(ast);
            Some(blocks::list::render_list(
                node, list_type, start, tight, options, depth,
            ))
        }
        NodeValue::Item(_) => {
            // Handled by list rendering
            None
        }
        NodeValue::BlockQuote => {
            drop(ast);
            Some(blocks::blockquote::render_blockquote(node, options, depth))
        }
        NodeValue::ThematicBreak => {
            drop(ast);
            Some(blocks::rule::render_rule(options))
        }
        NodeValue::Table(_) => {
            drop(ast);
            Some(blocks::table::render_table(node, options))
        }
        NodeValue::TableRow(_) | NodeValue::TableCell => {
            // Handled by table rendering
            None
        }
        NodeValue::HtmlBlock(hb) => {
            let literal = hb.literal.clone();
            drop(ast);
            Some(crate::html::render_html_block(&literal, options))
        }
        NodeValue::FootnoteDefinition(_) => {
            // Collected separately
            None
        }
        NodeValue::SoftBreak => None,
        NodeValue::LineBreak => None,
        _ => {
            // Try to render children
            drop(ast);
            let mut blocks = Vec::new();
            for child in node.children() {
                if let Some(block) = walk_block(child, options, depth) {
                    blocks.push(block);
                }
            }
            if blocks.is_empty() {
                None
            } else if blocks.len() == 1 {
                Some(blocks.into_iter().next().unwrap())
            } else {
                // Flatten multiple blocks as consecutive lines
                let mut all_lines = Vec::new();
                for block in blocks {
                    match block {
                        RenderedBlock::Lines(lines) => all_lines.extend(lines),
                        other => return Some(other),
                    }
                }
                Some(RenderedBlock::Lines(all_lines))
            }
        }
    }
}

/// Walk inline nodes and append styled segments to the current line
pub fn walk_inlines<'a>(
    node: &'a AstNode<'a>,
    line: &mut StyledLine,
    parent_style: &SegmentStyle,
    options: &RenderOptions,
) {
    for child in node.children() {
        let ast = child.data.borrow();
        match &ast.value {
            NodeValue::Text(text) => {
                let t = text.clone();
                drop(ast);
                line.push(t, parent_style.clone());
            }
            NodeValue::SoftBreak => {
                drop(ast);
                line.push(" ", parent_style.clone());
            }
            NodeValue::LineBreak => {
                drop(ast);
                line.push("\n", parent_style.clone());
            }
            NodeValue::Code(NodeCode { literal, .. }) => {
                let code_text = literal.clone();
                drop(ast);
                inline::render_code_span(&code_text, line, options);
            }
            NodeValue::Emph => {
                let mut style = parent_style.clone();
                style.italic = true;
                drop(ast);
                walk_inlines(child, line, &style, options);
            }
            NodeValue::Strong => {
                let mut style = parent_style.clone();
                style.bold = true;
                drop(ast);
                walk_inlines(child, line, &style, options);
            }
            NodeValue::Strikethrough => {
                let mut style = parent_style.clone();
                style.strikethrough = true;
                drop(ast);
                walk_inlines(child, line, &style, options);
            }
            NodeValue::Link(link) => {
                let url = link.url.clone();
                drop(ast);
                inline::render_link(child, &url, line, parent_style, options);
            }
            NodeValue::Image(link) => {
                let alt = link.title.clone();
                let url = link.url.clone();
                drop(ast);
                inline::render_image_inline(&alt, &url, line, options);
            }
            NodeValue::HtmlInline(raw) => {
                let html = raw.clone();
                drop(ast);
                crate::html::render_html_inline(&html, line, parent_style, options);
            }
            NodeValue::FootnoteReference(fref) => {
                let name_str = fref.name.clone();
                drop(ast);
                inline::render_footnote_ref(&name_str, line, options);
            }
            NodeValue::Superscript => {
                drop(ast);
                inline::render_superscript(child, line, parent_style, options);
            }
            _ => {
                drop(ast);
                walk_inlines(child, line, parent_style, options);
            }
        }
    }
}

/// Word-wrap a StyledLine into multiple lines to fit within width
pub fn wrap_line(line: StyledLine, width: usize) -> Vec<StyledLine> {
    if width == 0 {
        return vec![line];
    }

    use unicode_width::UnicodeWidthStr;

    // Flatten all text into a single string to find wrap points
    let total_width = line.content_width();
    if total_width <= width {
        return vec![line];
    }

    // Simple character-level wrapping with style tracking
    let mut result = Vec::new();
    let mut current = StyledLine::with_indent(line.indent);
    let mut col = 0;

    for segment in &line.segments {
        let mut remaining = segment.text.as_str();
        while !remaining.is_empty() {
            // Find next word boundary
            let (word, rest) = next_word(remaining);
            let word_width = word.width();

            if col + word_width > width && col > 0 {
                // Wrap to next line
                result.push(current);
                current = StyledLine::with_indent(line.indent);
                col = 0;
                // Skip leading space on new line
                let trimmed = word.trim_start();
                if !trimmed.is_empty() {
                    let w = trimmed.width();
                    current.push(trimmed.to_string(), segment.style.clone());
                    col += w;
                }
            } else {
                current.push(word.to_string(), segment.style.clone());
                col += word_width;
            }
            remaining = rest;
        }
    }

    if !current.is_empty() {
        result.push(current);
    }

    if result.is_empty() {
        result.push(StyledLine::new());
    }

    result
}

/// Split off the next word (including any trailing space)
fn next_word(s: &str) -> (&str, &str) {
    if s.is_empty() {
        return ("", "");
    }
    // Find end of whitespace then end of word, or vice versa
    let bytes = s.as_bytes();
    let start_is_space = bytes[0] == b' ';

    let mut i = 0;
    if start_is_space {
        // consume spaces
        while i < bytes.len() && bytes[i] == b' ' {
            i += 1;
        }
    } else {
        // consume non-spaces
        while i < bytes.len() && bytes[i] != b' ' {
            i += 1;
        }
    }
    (&s[..i], &s[i..])
}

/// Collect footnote definitions from the document
fn collect_footnotes<'a>(
    root: &'a AstNode<'a>,
    options: &RenderOptions,
    doc: &mut RenderedDocument,
) {
    for child in root.children() {
        let ast = child.data.borrow();
        if let NodeValue::FootnoteDefinition(fdef) = &ast.value {
            let name = fdef.name.clone();
            drop(ast);
            let mut blocks = Vec::new();
            for grandchild in child.children() {
                if let Some(block) = walk_block(grandchild, options, 0) {
                    blocks.push(block);
                }
            }
            doc.footnotes.push((name, blocks));
        } else {
            drop(ast);
        }
    }
}
