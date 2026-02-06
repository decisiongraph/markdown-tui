//! Heading rendering with level-based styling

use comrak::nodes::AstNode;

use crate::options::RenderOptions;
use crate::types::{RenderedBlock, SegmentStyle, StyledLine};
use crate::walker::walk_inlines;

/// Render a heading (H1-H6)
pub fn render_heading<'a>(
    node: &'a AstNode<'a>,
    level: u8,
    options: &RenderOptions,
) -> RenderedBlock {
    let (fg, bold) = match level {
        1 => (options.theme.h1_fg, true),
        2 => (options.theme.h2_fg, true),
        _ => (options.theme.h3_fg, true),
    };

    let style = SegmentStyle {
        bold,
        fg: Some(fg),
        ..Default::default()
    };

    let mut line = StyledLine::new();
    walk_inlines(node, &mut line, &style, options);

    let mut lines = vec![line];

    // Add underline for H1 and H2
    let width = lines[0].content_width();
    if width > 0 {
        match level {
            1 => {
                let mut underline = StyledLine::new();
                underline.push(
                    "━".repeat(width),
                    SegmentStyle {
                        fg: Some(fg),
                        ..Default::default()
                    },
                );
                lines.push(underline);
            }
            2 => {
                let mut underline = StyledLine::new();
                underline.push(
                    "─".repeat(width),
                    SegmentStyle {
                        fg: Some(fg),
                        ..Default::default()
                    },
                );
                lines.push(underline);
            }
            _ => {}
        }
    }

    RenderedBlock::Lines(lines)
}
