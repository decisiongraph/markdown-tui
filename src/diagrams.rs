//! Diagram rendering via graphs-tui (feature-gated)

#[cfg(feature = "diagrams")]
use crate::types::{RenderedBlock, StyledLine};

/// Render a diagram (mermaid/d2) to ASCII art
#[cfg(feature = "diagrams")]
pub fn render_diagram(_lang: &str, code: &str) -> RenderedBlock {
    // TODO: integrate with graphs-tui once API is confirmed
    let mut lines = Vec::new();
    let mut header = StyledLine::new();
    header.push_plain(&format!("[Diagram: {} lines of {} code]", code.lines().count(), _lang));
    lines.push(header);
    for line in code.lines() {
        let mut styled = StyledLine::new();
        styled.push_plain(line);
        lines.push(styled);
    }
    RenderedBlock::Lines(lines)
}
