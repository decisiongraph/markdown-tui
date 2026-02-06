//! Rendering options and theme configuration

use ratatui::style::Color;

/// Options controlling how markdown is rendered
#[derive(Debug, Clone)]
pub struct RenderOptions {
    /// Maximum width for rendered output (0 = no limit)
    pub width: usize,
    /// Whether to output ANSI color codes in string mode
    pub ansi_colors: bool,
    /// Theme colors
    pub theme: Theme,
    /// Whether to render images (requires feature)
    pub render_images: bool,
    /// Whether to render diagrams (requires feature)
    pub render_diagrams: bool,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            width: 80,
            ansi_colors: true,
            theme: Theme::default(),
            render_images: false,
            render_diagrams: false,
        }
    }
}

/// Color theme for rendered markdown
#[derive(Debug, Clone)]
pub struct Theme {
    pub h1_fg: Color,
    pub h2_fg: Color,
    pub h3_fg: Color,
    pub code_fg: Color,
    pub code_bg: Color,
    pub link_fg: Color,
    pub blockquote_fg: Color,
    pub blockquote_prefix_fg: Color,
    pub callout_note_fg: Color,
    pub callout_warning_fg: Color,
    pub callout_important_fg: Color,
    pub callout_tip_fg: Color,
    pub callout_caution_fg: Color,
    pub rule_fg: Color,
    pub table_border_fg: Color,
    pub code_block_border_fg: Color,
    pub checkbox_done_fg: Color,
    pub checkbox_todo_fg: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            h1_fg: Color::Cyan,
            h2_fg: Color::Green,
            h3_fg: Color::Yellow,
            code_fg: Color::Red,
            code_bg: Color::DarkGray,
            link_fg: Color::Blue,
            blockquote_fg: Color::Gray,
            blockquote_prefix_fg: Color::DarkGray,
            callout_note_fg: Color::Blue,
            callout_warning_fg: Color::Yellow,
            callout_important_fg: Color::Magenta,
            callout_tip_fg: Color::Green,
            callout_caution_fg: Color::Red,
            rule_fg: Color::DarkGray,
            table_border_fg: Color::DarkGray,
            code_block_border_fg: Color::DarkGray,
            checkbox_done_fg: Color::Green,
            checkbox_todo_fg: Color::DarkGray,
        }
    }
}
