//! Renders a ratatui buffer as an SVG image, for screenshots that are made
//! from the real UI and so never drift from it.

use std::fmt::Write as _;

use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Position;
use ratatui::style::{Color, Modifier};

/// Width of one terminal cell, in pixels.
pub const CELL_WIDTH: f64 = 9.0;
/// Height of one terminal cell, in pixels.
pub const CELL_HEIGHT: f64 = 19.0;
const FONT_SIZE: f64 = 15.0;
const PADDING: f64 = 16.0;
const BACKGROUND: &str = "#1e1f22";
const FOREGROUND: &str = "#d1d0c5";

/// The colour a terminal would plausibly show for `color`, or `None` for
/// the terminal default.
fn hex(color: Color) -> Option<String> {
    let named = match color {
        Color::Reset => return None,
        Color::Black => "#1e1f22",
        Color::Red => "#ca4754",
        Color::Green => "#7fb069",
        Color::Yellow => "#e2b714",
        Color::Blue => "#5e81ac",
        Color::Magenta => "#b48ead",
        Color::Cyan => "#88c0d0",
        Color::Gray => "#a6a69c",
        Color::DarkGray => "#646669",
        Color::LightRed => "#e06c75",
        Color::LightGreen => "#98c379",
        Color::LightYellow => "#f0d264",
        Color::LightBlue => "#81a1c1",
        Color::LightMagenta => "#c8a2c8",
        Color::LightCyan => "#a3d5e0",
        Color::White => "#ffffff",
        Color::Rgb(r, g, b) => return Some(format!("#{r:02x}{g:02x}{b:02x}")),
        Color::Indexed(i) => return Some(indexed(i)),
    };
    Some(named.to_owned())
}

/// The xterm 256-colour palette entry `i`, from the 6×6×6 cube or the
/// grey ramp. The 16 system colours fall back to the named table.
fn indexed(i: u8) -> String {
    let (r, g, b) = match i {
        0..=15 => {
            const SYSTEM: [Color; 16] = [
                Color::Black,
                Color::Red,
                Color::Green,
                Color::Yellow,
                Color::Blue,
                Color::Magenta,
                Color::Cyan,
                Color::Gray,
                Color::DarkGray,
                Color::LightRed,
                Color::LightGreen,
                Color::LightYellow,
                Color::LightBlue,
                Color::LightMagenta,
                Color::LightCyan,
                Color::White,
            ];
            return hex(SYSTEM[usize::from(i)]).unwrap_or_default();
        }
        16..=231 => {
            let level = |v: u8| if v == 0 { 0 } else { 55 + v * 40 };
            let n = i - 16;
            (level(n / 36), level(n / 6 % 6), level(n % 6))
        }
        232..=255 => {
            let v = 8 + (i - 232) * 10;
            (v, v, v)
        }
    };
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// What a run of cells looks like; neighbouring cells that agree are drawn
/// as one piece of text.
#[derive(Debug, Clone, PartialEq)]
struct Look {
    fg: Option<String>,
    bg: Option<String>,
    bold: bool,
    dim: bool,
    underline: bool,
}

impl Look {
    fn of(cell: &Cell) -> Self {
        let (mut fg, mut bg) = (hex(cell.fg), hex(cell.bg));
        if cell.modifier.contains(Modifier::REVERSED) {
            (fg, bg) = (
                bg.or_else(|| Some(BACKGROUND.into())),
                fg.or_else(|| Some(FOREGROUND.into())),
            );
        }
        Self {
            fg,
            bg,
            bold: cell.modifier.contains(Modifier::BOLD),
            dim: cell.modifier.contains(Modifier::DIM),
            underline: cell.modifier.contains(Modifier::UNDERLINED),
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn x_of(col: u16) -> f64 {
    PADDING + f64::from(col) * CELL_WIDTH
}

fn y_of(row: u16) -> f64 {
    PADDING + f64::from(row) * CELL_HEIGHT
}

/// Draws one run of same-looking cells starting at (`start`, `row`): its
/// background, its underline, and each stretch of non-blank cells as its own
/// text element. Keeping spaces out of the text stops renderers collapsing
/// them, and pinning each element's length keeps the columns aligned
/// whatever the font.
fn draw_run(out: &mut String, look: &Look, start: u16, row: u16, symbols: &[&str]) {
    let width = symbols.len() as f64 * CELL_WIDTH;
    let fg = look.fg.as_deref().unwrap_or(FOREGROUND);
    if let Some(bg) = &look.bg {
        let _ = writeln!(
            out,
            r#"<rect x="{}" y="{}" width="{width}" height="{CELL_HEIGHT}" fill="{bg}"/>"#,
            x_of(start),
            y_of(row),
        );
    }
    if look.underline {
        let _ = writeln!(
            out,
            r#"<rect x="{}" y="{}" width="{width}" height="1" fill="{fg}"/>"#,
            x_of(start),
            y_of(row) + CELL_HEIGHT - 3.0,
        );
    }
    let mut attrs = String::new();
    if look.fg.is_some() {
        let _ = write!(attrs, r#" fill="{fg}""#);
    }
    if look.bold {
        attrs.push_str(r#" font-weight="bold""#);
    }
    if look.dim {
        attrs.push_str(r#" opacity="0.6""#);
    }
    let blank = |s: &str| s.trim().is_empty();
    let mut i = 0;
    while i < symbols.len() {
        if blank(symbols[i]) {
            i += 1;
            continue;
        }
        let first = i;
        while i < symbols.len() && !blank(symbols[i]) {
            i += 1;
        }
        let col = start + first as u16;
        let _ = writeln!(
            out,
            r#"<text x="{}" y="{}" textLength="{}" lengthAdjust="spacingAndGlyphs"{attrs}>{}</text>"#,
            x_of(col),
            y_of(row) + CELL_HEIGHT * 0.75,
            (i - first) as f64 * CELL_WIDTH,
            escape(&symbols[first..i].concat()),
        );
    }
}

/// Draws `buffer` as an SVG document, with a bar caret at `caret` if given.
pub fn to_svg(buffer: &Buffer, caret: Option<Position>) -> String {
    let area = buffer.area;
    let width = PADDING * 2.0 + f64::from(area.width) * CELL_WIDTH;
    let height = PADDING * 2.0 + f64::from(area.height) * CELL_HEIGHT;

    let mut out = String::new();
    let _ = writeln!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">"#
    );
    let _ = writeln!(
        out,
        r#"<rect width="100%" height="100%" rx="8" fill="{BACKGROUND}"/>"#
    );
    let _ = writeln!(
        out,
        r#"<g font-family="ui-monospace, 'SF Mono', Menlo, Consolas, monospace" font-size="{FONT_SIZE}" fill="{FOREGROUND}" xml:space="preserve">"#
    );

    for row in 0..area.height {
        let mut col = 0;
        while col < area.width {
            let look = Look::of(&buffer[(area.x + col, area.y + row)]);
            let start = col;
            let mut symbols: Vec<&str> = Vec::new();
            while col < area.width {
                let cell = &buffer[(area.x + col, area.y + row)];
                if Look::of(cell) != look {
                    break;
                }
                symbols.push(cell.symbol());
                col += 1;
            }
            draw_run(&mut out, &look, start, row, &symbols);
        }
    }
    out.push_str("</g>\n");

    if let Some(Position { x, y }) = caret {
        let _ = writeln!(
            out,
            r#"<rect x="{}" y="{}" width="2" height="{}" fill="{}"/>"#,
            x_of(x.saturating_sub(area.x)),
            y_of(y.saturating_sub(area.y)) + 2.0,
            CELL_HEIGHT - 4.0,
            hex(Color::Yellow).unwrap_or_default(),
        );
    }
    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
mod tests {
    use ratatui::layout::Rect;
    use ratatui::style::Style;

    use super::*;

    fn buffer(lines: &[&str]) -> Buffer {
        Buffer::with_lines(lines.iter().copied())
    }

    #[test]
    fn sizes_the_image_to_the_buffer() {
        let svg = to_svg(&Buffer::empty(Rect::new(0, 0, 10, 2)), None);
        let width = PADDING * 2.0 + 10.0 * CELL_WIDTH;
        let height = PADDING * 2.0 + 2.0 * CELL_HEIGHT;
        assert!(svg.starts_with(&format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}""#
        )));
        assert!(svg.trim_end().ends_with("</svg>"));
        assert!(!svg.contains("<text"), "blank cells draw nothing");
    }

    #[test]
    fn groups_cells_of_one_style_and_escapes_text() {
        let mut buf = buffer(&["a<b & c"]);
        buf.set_style(Rect::new(4, 0, 3, 1), Style::new().fg(Color::Yellow));
        let svg = to_svg(&buf, None);
        assert!(svg.contains(">a&lt;b</text>"), "{svg}");
        assert!(svg.contains(r##"fill="#e2b714">&amp;</text>"##), "{svg}");
    }

    #[test]
    fn draws_backgrounds_modifiers_and_the_caret() {
        let mut buf = buffer(&["xy"]);
        let style = Style::new()
            .bg(Color::Rgb(1, 2, 3))
            .add_modifier(Modifier::BOLD | Modifier::UNDERLINED | Modifier::DIM);
        buf.set_style(Rect::new(0, 0, 1, 1), style);
        let svg = to_svg(&buf, Some(Position::new(1, 0)));
        assert!(svg.contains(r##"fill="#010203""##));
        assert!(svg.contains(r#"font-weight="bold""#));
        assert!(svg.contains(r#"height="1" fill="#), "an underline: {svg}");
        assert!(svg.contains(r#"opacity="0.6""#));
        let caret_x = PADDING + CELL_WIDTH;
        assert!(svg.contains(&format!(
            r#"<rect x="{caret_x}" y="{}" width="2""#,
            PADDING + 2.0
        )));
    }

    #[test]
    fn keeps_spaces_out_of_text_so_columns_stay_aligned() {
        let svg = to_svg(&buffer(&["  ab  cd"]), None);
        let a = PADDING + 2.0 * CELL_WIDTH;
        let c = PADDING + 6.0 * CELL_WIDTH;
        assert!(
            svg.contains(&format!(r#"<text x="{a}" "#)) && svg.contains(">ab</text>"),
            "{svg}"
        );
        assert!(
            svg.contains(&format!(r#"<text x="{c}" "#)) && svg.contains(">cd</text>"),
            "{svg}"
        );
    }

    #[test]
    fn reverses_colours() {
        let mut buf = buffer(&["r"]);
        buf.set_style(
            Rect::new(0, 0, 1, 1),
            Style::new().add_modifier(Modifier::REVERSED),
        );
        let svg = to_svg(&buf, None);
        assert!(svg.contains(&format!(r#"fill="{FOREGROUND}"/>"#)), "{svg}");
        assert!(
            svg.contains(&format!(r#"fill="{BACKGROUND}">r</text>"#)),
            "{svg}"
        );
    }

    #[test]
    fn maps_the_256_colour_palette() {
        assert_eq!(indexed(1), "#ca4754");
        assert_eq!(indexed(16), "#000000");
        assert_eq!(indexed(88), "#870000");
        assert_eq!(indexed(231), "#ffffff");
        assert_eq!(indexed(232), "#080808");
        assert_eq!(indexed(255), "#eeeeee");
        assert_eq!(hex(Color::Reset), None);
        for i in 0..=255 {
            assert_eq!(indexed(i).len(), 7, "{i}");
        }
    }
}
