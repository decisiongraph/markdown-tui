//! # markdown-tui
//!
//! Render GitHub Flavored Markdown beautifully in terminal UIs with ratatui.
//!
//! ## Features
//!
//! - Full GFM rendering: headings, lists, tables, code blocks, blockquotes
//! - Syntax highlighting via syntect
//! - Unicode box-drawing for tables and code blocks
//! - Callout support ([!NOTE], [!WARNING], etc.)
//! - Task lists with checkboxes
//! - Math rendering (LaTeX to Unicode)
//! - Inline styles: bold, italic, strikethrough, links
//! - Both string output (ANSI) and ratatui widget output
//!
//! ## Quick Start
//!
//! ```rust,no_run
//! use markdown_tui::render_markdown;
//!
//! let output = render_markdown("# Hello\n\nThis is **bold** and *italic*.");
//! println!("{}", output);
//! ```
//!
//! ## As a ratatui Widget
//!
//! ```rust,no_run
//! use markdown_tui::MarkdownWidget;
//! use ratatui::widgets::Block;
//!
//! let widget = MarkdownWidget::new("# Hello World")
//!     .block(Block::bordered().title("README"));
//! ```

pub mod blocks;
#[cfg(feature = "diagrams")]
pub mod diagrams;
pub mod html;
pub mod images;
pub mod inline;
pub mod math;
pub mod options;
pub mod parser;
pub mod stateful;
pub mod string_renderer;
pub mod types;
pub mod walker;
pub mod widget;

// Re-export main types
pub use options::RenderOptions;
pub use stateful::{MarkdownState, StatefulMarkdownWidget};
pub use types::{RenderedBlock, RenderedDocument, SegmentStyle, StyledLine, StyledSegment};
pub use widget::MarkdownWidget;

// Re-export math types for backward compat
pub use math::{CanvasMathWidget, MathBox, MathRenderer, MathWidget, MathWidgetState, RenderError};

/// Render markdown to an ANSI-colored string
pub fn render_markdown(source: &str) -> String {
    let options = RenderOptions::default();
    let doc = parser::parse_markdown(source, &options);
    string_renderer::render_to_ansi_string(&doc)
}

/// Render markdown to a plain string (no ANSI codes)
pub fn render_markdown_plain(source: &str) -> String {
    let options = RenderOptions::default();
    let doc = parser::parse_markdown(source, &options);
    string_renderer::render_to_plain_string(&doc)
}

/// Render markdown with custom options
pub fn render_markdown_with_options(source: &str, options: &RenderOptions) -> String {
    let doc = parser::parse_markdown(source, options);
    if options.ansi_colors {
        string_renderer::render_to_ansi_string(&doc)
    } else {
        string_renderer::render_to_plain_string(&doc)
    }
}

/// Render LaTeX math to a Unicode string (backward compat from tui-math)
pub fn render_latex(latex: &str) -> Result<String, RenderError> {
    let renderer = MathRenderer::new();
    renderer.render_latex(latex)
}

/// Render MathML to a Unicode string (backward compat from tui-math)
pub fn render_mathml(mathml: &str) -> Result<String, RenderError> {
    let renderer = MathRenderer::new();
    renderer.render_mathml(mathml)
}
