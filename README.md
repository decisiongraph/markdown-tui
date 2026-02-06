# markdown-tui

Render GitHub Flavored Markdown beautifully in terminal UIs with [ratatui](https://github.com/ratatui/ratatui).

Evolved from [tui-math](https://github.com/onnimonni/tui-math) — now a full GFM renderer with syntax highlighting, tables, callouts, task lists, and LaTeX math.

## Features

- **Full GFM** — headings, lists, tables, code blocks, blockquotes, thematic breaks
- **Syntax highlighting** — 100+ languages via [syntect](https://github.com/trishume/syntect)
- **Unicode box-drawing** — tables (`┌─┬─┐`) and code blocks (`┌─ rust ─┐`)
- **Callouts** — `[!NOTE]`, `[!WARNING]`, `[!TIP]`, `[!IMPORTANT]`, `[!CAUTION]`
- **Task lists** — `☑`/`☐` checkboxes with strikethrough for done items
- **LaTeX math** — `$$...$$` and ` ```math ` blocks rendered as Unicode
- **Inline styles** — **bold**, *italic*, ~~strikethrough~~, `code`, [links](), superscript
- **Nested lists** — ordered, unordered, and task lists with `●`/`○`/`▪` bullets
- **Footnotes** — collected and rendered at the bottom
- **HTML blocks** — `<details>`, `<kbd>`, `<br>`, `<sup>`, `<sub>`
- **Two output modes** — ANSI string output or native ratatui `Widget`
- **Theming** — fully customizable colors for every element
- **Scrollable widget** — stateful widget with scroll support for TUI apps

## Installation

```toml
[dependencies]
markdown-tui = "0.1"
```

### Optional features

```toml
[dependencies]
markdown-tui = { version = "0.1", features = ["diagrams", "images"] }
```

| Feature | Description | Dependency |
|---------|-------------|------------|
| `diagrams` | Mermaid/D2 diagram rendering as ASCII art | `graphs-tui` |
| `images` | Terminal image rendering | `ratatui-image` |

## Quick start

### Render to string

```rust
use markdown_tui::render_markdown;

let md = "# Hello\n\nThis is **bold** and *italic*.";
let output = render_markdown(md);
println!("{}", output);
```

Output (with ANSI colors):
```
Hello
━━━━━

This is bold and italic.
```

### Plain text (no ANSI)

```rust
use markdown_tui::render_markdown_plain;

let output = render_markdown_plain("## Section\n\n- item 1\n- item 2");
println!("{}", output);
```

### Custom options

```rust
use markdown_tui::{render_markdown_with_options, RenderOptions};
use markdown_tui::options::Theme;
use ratatui::style::Color;

let options = RenderOptions {
    width: 120,
    ansi_colors: true,
    theme: Theme {
        h1_fg: Color::Magenta,
        link_fg: Color::Cyan,
        ..Theme::default()
    },
    ..Default::default()
};

let output = render_markdown_with_options("# Custom themed", &options);
```

## ratatui widgets

### Stateless widget

`MarkdownWidget` parses and renders fresh every frame. Use for static content or when the source changes frequently.

```rust
use markdown_tui::MarkdownWidget;
use ratatui::widgets::Block;

let widget = MarkdownWidget::new("# Hello World\n\nSome **markdown** content.")
    .block(Block::bordered().title("README"))
    .width(80);

frame.render_widget(widget, area);
```

### Stateful widget with scroll

`StatefulMarkdownWidget` + `MarkdownState` for cached rendering and scroll support. Use for interactive viewers.

```rust
use markdown_tui::{MarkdownState, StatefulMarkdownWidget, RenderOptions};
use ratatui::widgets::Block;

// Initialize state once (or when content changes)
let mut state = MarkdownState::new();
state.set_content("# Long document\n\n...", &RenderOptions::default());

// In your render loop
let widget = StatefulMarkdownWidget::new()
    .block(Block::bordered().title("Viewer"));

widget.render(area, buf, &mut state);

// Handle scroll input
state.scroll_down(1);  // j key
state.scroll_up(1);    // k key
```

`MarkdownState` exposes `scroll` and `total_lines` for building scroll indicators.

## Rendering reference

### Headings

```markdown
# H1 — Bold + Cyan + ━━━ underline
## H2 — Bold + Green + ── underline
### H3-H6 — Bold + Yellow
```

### Lists

```markdown
- item          →  ● item
  - nested      →    ○ nested
    - deep      →      ▪ deep

1. first        →  1. first
2. second       →  2. second

- [x] done      →  ☑ done  (green, strikethrough)
- [ ] todo      →  ☐ todo  (gray)
```

### Tables

```markdown
| Feature | Status |
|---------|--------|
| Tables  | Done   |
```

Renders as:
```
┌───────────┬──────────┐
│ Feature   │ Status   │
├───────────┼──────────┤
│ Tables    │ Done     │
└───────────┴──────────┘
```

Headers are **bold**. Column alignment (`---:`, `:---:`) is respected.

### Code blocks

````markdown
```rust
fn main() {
    println!("Hello!");
}
```
````

Renders with a box border and syntect syntax highlighting:
```
┌─ rust ────────────────┐
│fn main() {            │
│    println!("Hello!");│
│}                      │
└───────────────────────┘
```

Supported languages: everything syntect supports (Rust, Python, JavaScript, Go, C, C++, Java, TypeScript, Ruby, Shell, SQL, HTML, CSS, JSON, YAML, TOML, Markdown, and 100+ more).

### Blockquotes

```markdown
> This is a quote.
```

Renders as:
```
│ This is a quote.
```

Blockquote text is gray and italic by default.

### Callouts (GFM)

```markdown
> [!NOTE]
> Useful information.

> [!WARNING]
> Be careful!
```

Renders as:
```
│ ℹ NOTE
│ Useful information.

│ ⚠ WARNING
│ Be careful!
```

Supported callouts: `[!NOTE]` (blue), `[!TIP]` (green), `[!IMPORTANT]` (magenta), `[!WARNING]` (yellow), `[!CAUTION]` (red).

### Inline styles

| Markdown | Rendering |
|---|---|
| `**bold**` | Bold modifier |
| `*italic*` | Italic modifier |
| `~~strike~~` | Strikethrough modifier |
| `` `code` `` | Red fg + dark bg |
| `[link](url)` | Blue + underline |
| `![img](path)` | `[Image: alt]` fallback |

### Thematic break

```markdown
---
```

Renders as a full-width `────────` line.

### Math blocks

````markdown
```math
\frac{-b \pm \sqrt{b^2 - 4ac}}{2a}
```
````

Rendered as Unicode math:
```
            ________
     -b ±  √b² - 4ac
x =  ───────────────
           2a
```

Also supports ` ```latex ` and ` ```tex ` as language identifiers.

### HTML elements

| HTML | Rendering |
|---|---|
| `<details><summary>...</summary>...</details>` | `▼ Summary` + indented body |
| `<kbd>key</kbd>` | `[key]` |
| `<br>` | Line break |
| `<sup>`, `<sub>` | Passed through |

### Footnotes

```markdown
Text with a footnote[^1].

[^1]: The footnote content.
```

References render as `[^1]` in blue. Definitions are collected and appended at the bottom with a `───` separator.

## LaTeX math rendering

The embedded math renderer (from the original tui-math crate) is fully available:

```rust
use markdown_tui::render_latex;

let rendered = render_latex(r"\frac{x^2 + 1}{y}")?;
println!("{}", rendered);
```

### Math widget

```rust
use markdown_tui::MathWidget;
use ratatui::widgets::Block;

let widget = MathWidget::new(r"\int_0^\infty e^{-x^2} dx")
    .block(Block::bordered().title("Math"));

frame.render_widget(widget, area);
```

### Supported LaTeX

| Category | Examples |
|---|---|
| Superscripts | `x^2`, `e^{i\pi}` |
| Subscripts | `a_1`, `x_{ij}` |
| Fractions | `\frac{a}{b}` |
| Square roots | `\sqrt{x}`, `\sqrt[3]{x}` |
| Greek letters | `\alpha`, `\beta`, `\Gamma` (~50 symbols) |
| Big operators | `\sum`, `\prod`, `\int`, `\oint` with limits |
| Relations | `\leq`, `\geq`, `\neq`, `\equiv`, `\approx` |
| Arrows | `\rightarrow`, `\Rightarrow`, `\leftrightarrow` |
| Functions | `\sin`, `\cos`, `\log`, `\lim`, `\max` |
| Delimiters | `\langle`, `\rangle`, `\lceil`, `\rfloor` |
| Accents | `\hat{x}`, `\bar{x}`, `\tilde{x}`, `\dot{x}` |

![Quadratic Formula](images/quadratic.png)

| Formula | Screenshot |
|---------|------------|
| `\int_0^\infty e^{-x^2} dx = \frac{\sqrt{\pi}}{2}` | ![Integral](images/integral.png) |
| `\sum_{n=1}^{\infty} \frac{1}{n^2} = \frac{\pi^2}{6}` | ![Sum](images/sum.png) |
| `\frac{d}{dx} x^n = nx^{n-1}` | ![Derivative](images/derivative.png) |
| `e^{i\pi} + 1 = 0` | ![Euler](images/euler.png) |

## Theming

Every element color is customizable via `Theme`:

```rust
use markdown_tui::options::Theme;
use ratatui::style::Color;

let theme = Theme {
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
};
```

## Architecture

```
Markdown source
    │
    ▼
comrak (GFM parser) ──► AST
    │
    ▼
walker.rs ──► dispatch per node type
    │
    ├── blocks/heading.rs     → styled lines with underlines
    ├── blocks/list.rs        → bullets, numbers, task checkboxes
    ├── blocks/table.rs       → Unicode box-drawing grid
    ├── blocks/code.rs        → syntect highlighting + box border
    │   ├── math code blocks  → math/renderer.rs (LaTeX→Unicode)
    │   └── diagram blocks    → diagrams.rs (graphs-tui)
    ├── blocks/blockquote.rs  → │ prefix + callout detection
    ├── blocks/rule.rs        → ─── horizontal rule
    ├── inline.rs             → bold/italic/code/link/image
    └── html.rs               → <details>, <kbd>, <br>
    │
    ▼
RenderedDocument (Vec<RenderedBlock>)
    │
    ├──► string_renderer.rs   → ANSI or plain String
    └──► widget.rs            → ratatui Lines → Paragraph
```

The intermediate representation (`RenderedBlock`, `StyledLine`, `StyledSegment`) decouples parsing from output, making it possible to target both string and widget output from the same parse.

## Examples

Run the interactive demo (scrollable markdown viewer):

```sh
cargo run
```

Math rendering examples:

```sh
cargo run --example simple
cargo run --example render_to_text
cargo run --example canvas_equation
```

## API summary

### Functions

| Function | Description |
|---|---|
| `render_markdown(src)` | Markdown → ANSI string |
| `render_markdown_plain(src)` | Markdown → plain string |
| `render_markdown_with_options(src, opts)` | Markdown → string with custom options |
| `render_latex(latex)` | LaTeX → Unicode string |
| `render_mathml(mathml)` | MathML → Unicode string |

### Widgets

| Type | Description |
|---|---|
| `MarkdownWidget` | Stateless markdown widget (parses each frame) |
| `StatefulMarkdownWidget` | Cached markdown widget with scroll |
| `MarkdownState` | State for `StatefulMarkdownWidget` |
| `MathWidget` | LaTeX math widget (single formula) |

### Types

| Type | Description |
|---|---|
| `RenderOptions` | Width, ANSI toggle, theme, feature flags |
| `Theme` | Colors for every markdown element |
| `RenderedDocument` | Parsed document: blocks + footnotes |
| `RenderedBlock` | Single block: Lines, Grid, Collapsible, Image, Blank |
| `StyledLine` | Line of styled segments + indent |
| `StyledSegment` | Text + style (bold, italic, fg, bg, link) |

## How it works

1. **Parse** — comrak parses GFM markdown into an AST with all extensions enabled (tables, task lists, footnotes, strikethrough, autolinks, superscript, description lists)
2. **Walk** — recursive AST walker dispatches each node to a specialized block or inline renderer
3. **Render blocks** — each block renderer produces `RenderedBlock` variants containing `StyledLine`s with per-segment styling
4. **Highlight** — code blocks are highlighted via syntect with the base16-ocean.dark theme; math blocks are rendered via LaTeX→MathML→Unicode pipeline
5. **Output** — the `RenderedDocument` is converted either to an ANSI/plain string or to ratatui `Line`/`Span` types for widget rendering

## License

MIT
