use clap::{Parser, ValueEnum};
use std::io::{self, IsTerminal, Read, Write};
use tintline::{Color, ColorLevel, Style};

#[derive(Clone, Copy, ValueEnum)]
enum Level {
    Auto,
    Never,
    Basic,
    Ansi256,
    Truecolor,
}

/// Add terminal colours to text or stdin. Redirected output is plain by default.
#[derive(Parser)]
#[command(version, about)]
struct Args {
    #[arg(short, long, value_delimiter = ',')]
    style: Vec<String>,
    #[arg(long)]
    fg: Option<Color>,
    #[arg(long)]
    bg: Option<Color>,
    #[arg(long, value_enum, default_value = "auto")]
    color: Level,
    #[arg(long)]
    no_newline: bool,
    text: Vec<String>,
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let a = Args::parse();
    let level = match a.color {
        Level::Auto => ColorLevel::from_environment(io::stdout().is_terminal()),
        Level::Never => ColorLevel::None,
        Level::Basic => ColorLevel::Basic,
        Level::Ansi256 => ColorLevel::Ansi256,
        Level::Truecolor => ColorLevel::TrueColor,
    };
    let mut style = Style::new(level);
    for name in a.style {
        style = style.named(&name)?;
    }
    if let Some(c) = a.fg {
        style = style.fg(c)?;
    }
    if let Some(c) = a.bg {
        style = style.bg(c)?;
    }
    let text = if a.text.is_empty() {
        let mut text = String::new();
        io::stdin()
            .take(16 * 1024 * 1024 + 1)
            .read_to_string(&mut text)?;
        if text.len() > 16 * 1024 * 1024 {
            return Err("stdin exceeds 16 MiB".into());
        }
        text
    } else {
        a.text.join(" ")
    };
    let mut out = io::stdout().lock();
    out.write_all(style.paint(&text).as_bytes())?;
    if !a.no_newline && !text.ends_with('\n') {
        writeln!(out)?;
    }
    Ok(())
}
fn main() {
    if let Err(e) = run() {
        if e.downcast_ref::<io::Error>()
            .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe)
        {
            return;
        }
        eprintln!("tintline: {e}");
        std::process::exit(2);
    }
}
