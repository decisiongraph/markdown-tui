//! List rendering: ordered, unordered, task lists with nesting

use comrak::nodes::{AstNode, ListType, NodeValue};

use crate::options::RenderOptions;
use crate::types::{RenderedBlock, SegmentStyle, StyledLine};
use crate::walker::{walk_block, walk_inlines};

const BULLETS: &[&str] = &["●", "○", "▪"];

/// Render a list (ordered or unordered)
pub fn render_list<'a>(
    node: &'a AstNode<'a>,
    list_type: ListType,
    start: usize,
    _tight: bool,
    options: &RenderOptions,
    depth: usize,
) -> RenderedBlock {
    let mut all_lines = Vec::new();
    let indent = depth * 2;

    for (idx, child) in node.children().enumerate() {
        let ast = child.data.borrow();
        if let NodeValue::Item(_) = ast.value {
            drop(ast);

            // Detect task list from first child paragraph
            let task_status = detect_task_status(child);

            // Build bullet/number prefix
            let prefix = match list_type {
                ListType::Bullet => {
                    let bullet_idx = depth.min(BULLETS.len() - 1);
                    if let Some(checked) = task_status {
                        if checked {
                            format!(
                                "{:indent$}{}",
                                "",
                                format_args!("☑ "),
                                indent = indent
                            )
                        } else {
                            format!(
                                "{:indent$}{}",
                                "",
                                format_args!("☐ "),
                                indent = indent
                            )
                        }
                    } else {
                        format!(
                            "{:indent$}{} ",
                            "",
                            BULLETS[bullet_idx],
                            indent = indent
                        )
                    }
                }
                ListType::Ordered => {
                    let num = start + idx;
                    format!("{:indent$}{}. ", "", num, indent = indent)
                }
            };

            // Render item content
            let mut first_line = true;
            let prefix_width = prefix.chars().count();

            for item_child in child.children() {
                let item_ast = item_child.data.borrow();
                match &item_ast.value {
                    NodeValue::Paragraph => {
                        drop(item_ast);
                        let mut line = StyledLine::new();
                        if first_line {
                            // Apply task styling
                            if let Some(checked) = task_status {
                                let style = if checked {
                                    SegmentStyle {
                                        fg: Some(options.theme.checkbox_done_fg),
                                        strikethrough: checked,
                                        ..Default::default()
                                    }
                                } else {
                                    SegmentStyle {
                                        fg: Some(options.theme.checkbox_todo_fg),
                                        ..Default::default()
                                    }
                                };
                                line.push_plain(&prefix);
                                walk_inlines_skip_tasklist(item_child, &mut line, &style, options);
                            } else {
                                line.push_plain(&prefix);
                                walk_inlines(
                                    item_child,
                                    &mut line,
                                    &SegmentStyle::default(),
                                    options,
                                );
                            }
                            first_line = false;
                        } else {
                            line.push_plain(" ".repeat(prefix_width));
                            walk_inlines(
                                item_child,
                                &mut line,
                                &SegmentStyle::default(),
                                options,
                            );
                        }
                        all_lines.push(line);
                    }
                    NodeValue::List(sub_list) => {
                        let sub_type = sub_list.list_type;
                        let sub_start = sub_list.start;
                        let sub_tight = sub_list.tight;
                        drop(item_ast);
                        if let RenderedBlock::Lines(sub_lines) = render_list(
                            item_child,
                            sub_type,
                            sub_start,
                            sub_tight,
                            options,
                            depth + 1,
                        ) {
                            all_lines.extend(sub_lines);
                        }
                    }
                    _ => {
                        drop(item_ast);
                        if let Some(RenderedBlock::Lines(lines)) =
                            walk_block(item_child, options, depth)
                        {
                            for l in lines {
                                if first_line {
                                    let mut prefixed = StyledLine::new();
                                    prefixed.push_plain(&prefix);
                                    prefixed.segments.extend(l.segments);
                                    all_lines.push(prefixed);
                                    first_line = false;
                                } else {
                                    let mut prefixed = StyledLine::new();
                                    prefixed.push_plain(" ".repeat(prefix_width));
                                    prefixed.segments.extend(l.segments);
                                    all_lines.push(prefixed);
                                }
                            }
                        }
                    }
                }
            }
        } else {
            drop(ast);
        }
    }

    RenderedBlock::Lines(all_lines)
}

/// Detect if a list item is a task list item, returns Some(checked) or None
fn detect_task_status<'a>(item_node: &'a AstNode<'a>) -> Option<bool> {
    // Look at the first child paragraph's first child for TaskItem
    if let Some(first_child) = item_node.children().next() {
        let ast = first_child.data.borrow();
        if let NodeValue::Paragraph = ast.value {
            drop(ast);
            if let Some(inline) = first_child.children().next() {
                let iast = inline.data.borrow();
                if let NodeValue::TaskItem(checked) = &iast.value {
                    let c = checked.is_some();
                    drop(iast);
                    return Some(c);
                }
            }
        }
    }
    None
}

/// Walk inlines but skip the TaskItem marker node
fn walk_inlines_skip_tasklist<'a>(
    node: &'a AstNode<'a>,
    line: &mut StyledLine,
    style: &SegmentStyle,
    options: &RenderOptions,
) {
    for child in node.children() {
        let ast = child.data.borrow();
        if let NodeValue::TaskItem(_) = ast.value {
            drop(ast);
            continue; // Skip task checkbox — we render it as part of bullet
        }
        drop(ast);
        // Re-walk this child as an inline
        let ast2 = child.data.borrow();
        match &ast2.value {
            NodeValue::Text(t) => {
                let text = t.clone();
                drop(ast2);
                line.push(text, style.clone());
            }
            NodeValue::SoftBreak => {
                drop(ast2);
                line.push(" ", style.clone());
            }
            _ => {
                drop(ast2);
                walk_inlines(child, line, style, options);
            }
        }
    }
}
