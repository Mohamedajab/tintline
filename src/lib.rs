//! Composable terminal styles, without a runtime or library dependencies.
//!
//! ```
//! use tintline::{Color, ColorLevel, Style};
//! let style = Style::new(ColorLevel::TrueColor).bold().fg(Color::Rgb(85, 170, 255)).unwrap();
//! assert_eq!(style.paint("ready"), "\x1b[1m\x1b[38;2;85;170;255mready\x1b[39m\x1b[22m");
//! ```

use std::{env, error::Error, fmt, str::FromStr};

/// The colour capability of an output stream.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorLevel {
    None,
    Basic,
    Ansi256,
    TrueColor,
}

impl ColorLevel {
    /// Read NO_COLOR, FORCE_COLOR, TERM and COLORTERM for a specific stream.
    /// FORCE_COLOR takes priority; absent an override, redirected output is plain.
    pub fn from_environment(is_terminal: bool) -> Self {
        if let Ok(force) = env::var("FORCE_COLOR") {
            return match force.as_str() {
                "0" => Self::None,
                "2" => Self::Ansi256,
                "3" => Self::TrueColor,
                _ => Self::Basic,
            };
        }
        if env::var_os("NO_COLOR").is_some_and(|v| !v.is_empty()) || !is_terminal {
            return Self::None;
        }
        let term = env::var("TERM").unwrap_or_default();
        if term == "dumb" {
            return Self::None;
        }
        if matches!(env::var("COLORTERM").as_deref(), Ok("truecolor" | "24bit")) {
            Self::TrueColor
        } else if term.contains("256color") {
            Self::Ansi256
        } else {
            Self::Basic
        }
    }
}

/// Basic palette index 0–15, extended palette index 0–255, or RGB.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    Basic(u8),
    Ansi256(u8),
    Rgb(u8, u8, u8),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StyleError(pub &'static str);
impl fmt::Display for StyleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}
impl Error for StyleError {}

impl FromStr for Color {
    type Err = StyleError;
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let text = input.strip_prefix('#').unwrap_or(input);
        if input.starts_with('#') {
            let text = if text.len() == 3 && text.is_ascii() {
                text.chars().flat_map(|c| [c, c]).collect::<String>()
            } else {
                text.to_string()
            };
            if text.len() != 6 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(StyleError("expected #RGB or #RRGGBB"));
            }
            let n = u32::from_str_radix(&text, 16).map_err(|_| StyleError("invalid hex colour"))?;
            return Ok(Self::Rgb((n >> 16) as u8, (n >> 8) as u8, n as u8));
        }
        if let Ok(n) = text.parse::<u8>() {
            return Ok(Self::Ansi256(n));
        }
        const NAMES: [&str; 16] = [
            "black",
            "red",
            "green",
            "yellow",
            "blue",
            "magenta",
            "cyan",
            "white",
            "bright-black",
            "bright-red",
            "bright-green",
            "bright-yellow",
            "bright-blue",
            "bright-magenta",
            "bright-cyan",
            "bright-white",
        ];
        if matches!(text, "gray" | "grey") {
            return Ok(Self::Basic(8));
        }
        NAMES
            .iter()
            .position(|n| *n == text)
            .map(|n| Self::Basic(n as u8))
            .ok_or(StyleError(
                "expected a colour name, 0–255 palette index, or #RRGGBB",
            ))
    }
}

fn rgb256(r: u8, g: u8, b: u8) -> u8 {
    if r == g && g == b {
        if r < 8 {
            16
        } else if r > 248 {
            231
        } else {
            (((f64::from(r) - 8.0) / 247.0) * 24.0).round() as u8 + 232
        }
    } else {
        (16.0
            + 36.0 * (f64::from(r) / 255.0 * 5.0).round()
            + 6.0 * (f64::from(g) / 255.0 * 5.0).round()
            + (f64::from(b) / 255.0 * 5.0).round()) as u8
    }
}

fn ansi16(n: u8) -> u8 {
    if n < 8 {
        return 30 + n;
    }
    if n < 16 {
        return 90 + n - 8;
    }
    let (r, g, b) = if n >= 232 {
        let v = (f64::from(n - 232) * 10.0 + 8.0) / 255.0;
        (v, v, v)
    } else {
        let n = n - 16;
        (
            f64::from(n / 36) / 5.0,
            f64::from(n % 36 / 6) / 5.0,
            f64::from(n % 6) / 5.0,
        )
    };
    let value = r.max(g).max(b) * 2.0;
    if value == 0.0 {
        return 30;
    }
    30 + ((b.round() as u8) << 2 | (g.round() as u8) << 1 | r.round() as u8)
        + if value == 2.0 { 60 } else { 0 }
}

impl Color {
    fn open(self, level: ColorLevel, target: u8) -> Result<String, StyleError> {
        let palette = match self {
            Self::Basic(n) if n < 16 => n,
            Self::Basic(_) => return Err(StyleError("basic palette index must be 0–15")),
            Self::Ansi256(n) => n,
            Self::Rgb(r, g, b) => rgb256(r, g, b),
        };
        let code = match (self, level) {
            (Self::Basic(n), _) => {
                if n < 8 {
                    30 + n
                } else {
                    90 + n - 8
                }
            }
            (_, ColorLevel::Basic | ColorLevel::None) => ansi16(palette),
            (Self::Rgb(r, g, b), ColorLevel::TrueColor) => {
                return Ok(format!("\x1b[{};2;{r};{g};{b}m", 38 + target))
            }
            _ => return Ok(format!("\x1b[{};5;{palette}m", 38 + target)),
        };
        Ok(if target == 20 {
            format!(
                "\x1b[58;5;{}m",
                if code < 90 { code - 30 } else { code - 90 + 8 }
            )
        } else {
            format!("\x1b[{}m", code + target)
        })
    }
}

/// A reusable chain of terminal styles. Painting leaves embedded escape codes intact.
#[derive(Clone, Debug)]
pub struct Style {
    level: ColorLevel,
    codes: Vec<(String, String)>,
    visible: bool,
}

impl Style {
    pub fn new(level: ColorLevel) -> Self {
        Self {
            level,
            codes: Vec::new(),
            visible: false,
        }
    }
    fn code(mut self, open: &str, close: &str) -> Self {
        self.codes
            .push((format!("\x1b[{open}m"), format!("\x1b[{close}m")));
        self
    }
    /// Accept a Chalk-style named modifier or named foreground/background colour.
    pub fn named(self, name: &str) -> Result<Self, StyleError> {
        let pair = match name {
            "reset" => ("0", "0"),
            "bold" => ("1", "22"),
            "dim" => ("2", "22"),
            "italic" => ("3", "23"),
            "underline" => ("4", "24"),
            "underlineDouble" => ("4:2", "24"),
            "underlineCurly" => ("4:3", "24"),
            "underlineDotted" => ("4:4", "24"),
            "underlineDashed" => ("4:5", "24"),
            "overline" => ("53", "55"),
            "inverse" => ("7", "27"),
            "hidden" => ("8", "28"),
            "strikethrough" => ("9", "29"),
            "visible" => {
                return Ok(Self {
                    visible: true,
                    ..self
                })
            }
            _ => {
                let (target, text) = if let Some(s) = name.strip_prefix("bg") {
                    (10, s)
                } else if let Some(s) = name.strip_prefix("underline") {
                    (20, s)
                } else {
                    (0, name)
                };
                let mut text = text.to_ascii_lowercase();
                if let Some(s) = text.strip_suffix("bright") {
                    text = format!("bright-{s}");
                }
                return self.color(text.parse()?, target);
            }
        };
        Ok(self.code(pair.0, pair.1))
    }
    fn color(mut self, color: Color, target: u8) -> Result<Self, StyleError> {
        self.codes.push((
            color.open(self.level, target)?,
            format!("\x1b[{}m", 39 + target),
        ));
        Ok(self)
    }
    /// Named ANSI colours can also be passed via [`Style::named`].
    pub fn fg(self, color: Color) -> Result<Self, StyleError> {
        self.color(color, 0)
    }
    pub fn bg(self, color: Color) -> Result<Self, StyleError> {
        self.color(color, 10)
    }
    pub fn underline_color(self, color: Color) -> Result<Self, StyleError> {
        self.color(color, 20)
    }
    pub fn bold(self) -> Self {
        self.code("1", "22")
    }
    pub fn dim(self) -> Self {
        self.code("2", "22")
    }
    pub fn italic(self) -> Self {
        self.code("3", "23")
    }
    pub fn underline(self) -> Self {
        self.code("4", "24")
    }
    pub fn paint(&self, text: impl AsRef<str>) -> String {
        let text = text.as_ref();
        if text.is_empty() || self.level == ColorLevel::None {
            return if self.visible {
                String::new()
            } else {
                text.to_string()
            };
        }
        if self.codes.is_empty() {
            return text.to_string();
        }
        let open = self.codes.iter().map(|p| p.0.as_str()).collect::<String>();
        let close = self
            .codes
            .iter()
            .rev()
            .map(|p| p.1.as_str())
            .collect::<String>();
        let mut text = text.to_string();
        for (start, end) in self.codes.iter().rev() {
            text = text.replace(end, &format!("{end}{start}"));
        }
        let mut body = String::new();
        for part in text.split_inclusive('\n') {
            if let Some(line) = part.strip_suffix('\n') {
                let (line, newline) = line
                    .strip_suffix('\r')
                    .map_or((line, "\n"), |s| (s, "\r\n"));
                body.push_str(line);
                body.push_str(&close);
                body.push_str(newline);
                body.push_str(&open);
            } else {
                body.push_str(part);
            }
        }
        open + &body + &close
    }
}
