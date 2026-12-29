//! Terminal drawing: colour, bars and padding. Truecolor when the terminal is
//! a TTY and NO_COLOR is unset; plain text otherwise.

use std::io::IsTerminal;

/// Red, green, blue.
pub type Rgb = (u8, u8, u8);

pub struct Style {
    color: bool,
    pub width: usize,
}

pub const AMBER: Rgb = (255, 181, 84);
pub const CYAN: Rgb = (94, 200, 255);
pub const GREY: Rgb = (120, 124, 132);
const DIM: Rgb = (88, 92, 100);
pub const TEXT: Rgb = (220, 222, 226);
pub const RED: Rgb = (255, 107, 107);
pub const VIOLET: Rgb = (186, 146, 255);
pub const GREEN: Rgb = (126, 231, 135);

/// Distinct hues for bounded contexts (shared with the HTML report).
pub const CONTEXT_HUES: [Rgb; 10] = [
    (255, 181, 84),
    (126, 231, 135),
    (255, 128, 171),
    (200, 150, 255),
    (255, 220, 110),
    (255, 150, 110),
    (170, 210, 120),
    (240, 160, 230),
    (230, 200, 160),
    (208, 240, 128),
];

impl Style {
    pub fn detect(force_color: Option<bool>) -> Style {
        let tty = std::io::stdout().is_terminal();
        let color = force_color.unwrap_or(tty && std::env::var_os("NO_COLOR").is_none());
        let width = terminal_size::terminal_size().map(|(w, _)| w.0 as usize).unwrap_or(100).clamp(60, 160);
        Style { color, width }
    }

    pub fn fg(&self, c: Rgb, s: &str) -> String {
        if self.color { format!("\x1b[38;2;{};{};{}m{s}\x1b[0m", c.0, c.1, c.2) } else { s.to_string() }
    }

    pub fn bold(&self, s: &str) -> String {
        if self.color { format!("\x1b[1m{s}\x1b[0m") } else { s.to_string() }
    }

    pub fn dim(&self, s: &str) -> String {
        self.fg(DIM, s)
    }

    /// As many of the words, each with the columns it takes, as fit side by
    /// side, and the columns they take together.
    pub fn listed_within<'a>(&self, words: impl Iterator<Item = (&'a str, usize, Rgb)>, budget: usize) -> (String, usize) {
        let mut out = String::new();
        let mut used = 0;
        for (i, (word, columns, color)) in words.enumerate() {
            let add = columns + if i > 0 { 3 } else { 0 };
            if used + add > budget {
                break;
            }
            if i > 0 {
                out.push_str(&self.dim(" · "));
            }
            out.push_str(&self.fg(color, word));
            used += add;
        }
        (out, used)
    }
}

fn lerp(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

/// Altitude colour: cyan (machine) -> amber (business).
pub fn alt_color(a: f32) -> Rgb {
    lerp(CYAN, AMBER, a)
}

const EIGHTHS: [&str; 9] = ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];

/// Separation fitness: red when tangled, green when clean.
pub fn fit_color(f: f32) -> Rgb {
    let t = ((f - 0.5) / 0.5).clamp(0.0, 1.0);
    if t < 0.5 { lerp(RED, AMBER, t * 2.0) } else { lerp(AMBER, GREEN, (t - 0.5) * 2.0) }
}

pub fn bar(frac: f32, width: usize) -> String {
    let cells = (frac.clamp(0.0, 1.0) * width as f32 * 8.0).round() as usize;
    let mut s = "█".repeat(cells / 8);
    s.push_str(EIGHTHS[cells % 8]);
    let used = cells / 8 + usize::from(cells % 8 > 0);
    s.push_str(&" ".repeat(width.saturating_sub(used)));
    s
}

pub fn pad(s: &str, w: usize) -> String {
    let n = s.chars().count();
    if n >= w {
        let mut t: String = s.chars().take(w.saturating_sub(1)).collect();
        t.push('…');
        t
    } else {
        format!("{s}{}", " ".repeat(w - n))
    }
}

pub fn rpad(s: &str, w: usize) -> String {
    let n = s.chars().count();
    if n >= w { s.to_string() } else { format!("{}{s}", " ".repeat(w - n)) }
}

pub fn human(n: u64) -> String {
    match n {
        0..=9_999 => n.to_string(),
        10_000..=999_999 => format!("{:.1}k", n as f64 / 1000.0).replace(".0k", "k"),
        _ => format!("{:.1}M", n as f64 / 1e6),
    }
}
