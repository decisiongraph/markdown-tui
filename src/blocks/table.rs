//! Table rendering with Unicode box-drawing characters

use comrak::nodes::{AstNode, NodeValue};

use crate::options::RenderOptions;
use crate::types::{RenderedBlock, SegmentStyle, StyledLine, StyledSegment};
use crate::walker::walk_inlines;

/// Render a GFM table with box-drawing borders
pub fn render_table<'a>(node: &'a AstNode<'a>, options: &RenderOptions) -> RenderedBlock {
    // Collect all rows and cells
    let mut rows: Vec<Vec<Vec<StyledSegment>>> = Vec::new();
    let mut alignments: Vec<comrak::nodes::TableAlignment> = Vec::new();

    // Get column alignments from Table node
    {
        let ast = node.data.borrow();
        if let NodeValue::Table(ref table_data) = ast.value {
            alignments = table_data.alignments.clone();
        }
    }

    for row_node in node.children() {
        let ast = row_node.data.borrow();
        if let NodeValue::TableRow(_) = ast.value {
            drop(ast);
            let mut row = Vec::new();
            for cell_node in row_node.children() {
                let cell_ast = cell_node.data.borrow();
                if let NodeValue::TableCell = cell_ast.value {
                    drop(cell_ast);
                    let mut line = StyledLine::new();
                    walk_inlines(cell_node, &mut line, &SegmentStyle::default(), options);
                    row.push(line.segments);
                } else {
                    drop(cell_ast);
                }
            }
            rows.push(row);
        } else {
            drop(ast);
        }
    }

    if rows.is_empty() {
        return RenderedBlock::Lines(vec![]);
    }

    // Calculate column widths
    let num_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut col_widths = vec![0usize; num_cols];

    for row in &rows {
        for (j, cell) in row.iter().enumerate() {
            use unicode_width::UnicodeWidthStr;
            let cell_width: usize = cell.iter().map(|s| s.text.as_str().width()).sum();
            if j < col_widths.len() {
                col_widths[j] = col_widths[j].max(cell_width);
            }
        }
    }

    // Ensure minimum column width
    for w in &mut col_widths {
        *w = (*w).max(3);
    }

    let border_style = SegmentStyle {
        fg: Some(options.theme.table_border_fg),
        ..Default::default()
    };

    let mut lines = Vec::new();

    // Top border: ┌───┬───┐
    let mut top = StyledLine::new();
    top.push("┌", border_style.clone());
    for (i, w) in col_widths.iter().enumerate() {
        top.push("─".repeat(w + 2), border_style.clone());
        if i < num_cols - 1 {
            top.push("┬", border_style.clone());
        }
    }
    top.push("┐", border_style.clone());
    lines.push(top);

    for (row_idx, row) in rows.iter().enumerate() {
        // Data row
        let mut data_line = StyledLine::new();
        data_line.push("│", border_style.clone());
        for (j, cell) in row.iter().enumerate() {
            use unicode_width::UnicodeWidthStr;
            let cell_width: usize = cell.iter().map(|s| s.text.as_str().width()).sum();
            let col_w = col_widths.get(j).copied().unwrap_or(3);
            let padding = col_w.saturating_sub(cell_width);

            data_line.push(" ", SegmentStyle::default());

            // Apply alignment
            let align = alignments.get(j).copied().unwrap_or(comrak::nodes::TableAlignment::None);
            let (left_pad, right_pad) = match align {
                comrak::nodes::TableAlignment::Center => (padding / 2, padding - padding / 2),
                comrak::nodes::TableAlignment::Right => (padding, 0),
                _ => (0, padding),
            };

            if left_pad > 0 {
                data_line.push_plain(" ".repeat(left_pad));
            }

            // Bold header row (first row)
            for seg in cell {
                if row_idx == 0 {
                    let mut header_style = seg.style.clone();
                    header_style.bold = true;
                    data_line.push(seg.text.clone(), header_style);
                } else {
                    data_line.push_styled(seg.clone());
                }
            }

            if right_pad > 0 {
                data_line.push_plain(" ".repeat(right_pad));
            }

            data_line.push(" ", SegmentStyle::default());
            data_line.push("│", border_style.clone());
        }
        // Fill missing columns
        for j in row.len()..num_cols {
            let col_w = col_widths.get(j).copied().unwrap_or(3);
            data_line.push_plain(" ".repeat(col_w + 2));
            data_line.push("│", border_style.clone());
        }
        lines.push(data_line);

        // Separator after header (first row)
        if row_idx == 0 {
            let mut sep = StyledLine::new();
            sep.push("├", border_style.clone());
            for (i, w) in col_widths.iter().enumerate() {
                sep.push("─".repeat(w + 2), border_style.clone());
                if i < num_cols - 1 {
                    sep.push("┼", border_style.clone());
                }
            }
            sep.push("┤", border_style.clone());
            lines.push(sep);
        }
    }

    // Bottom border: └───┴───┘
    let mut bottom = StyledLine::new();
    bottom.push("└", border_style.clone());
    for (i, w) in col_widths.iter().enumerate() {
        bottom.push("─".repeat(w + 2), border_style.clone());
        if i < num_cols - 1 {
            bottom.push("┴", border_style.clone());
        }
    }
    bottom.push("┘", border_style.clone());
    lines.push(bottom);

    RenderedBlock::Lines(lines)
}
