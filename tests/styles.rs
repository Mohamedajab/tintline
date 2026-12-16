use tintline::{Color, ColorLevel, Style};

#[test]
fn upstream_parity() {
    let fixtures: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("parity.json")).unwrap();
    for case in &fixtures {
        let level = match case["level"].as_u64().unwrap() {
            0 => ColorLevel::None,
            1 => ColorLevel::Basic,
            2 => ColorLevel::Ansi256,
            _ => ColorLevel::TrueColor,
        };
        let mut style = Style::new(level);
        for op in case["ops"].as_array().unwrap() {
            if let Some(name) = op.as_str() {
                style = style.named(name).unwrap();
            } else {
                let a = op.as_array().unwrap();
                let color = if a[1].is_array() {
                    let rgb = a[1].as_array().unwrap();
                    Color::Rgb(
                        rgb[0].as_u64().unwrap() as u8,
                        rgb[1].as_u64().unwrap() as u8,
                        rgb[2].as_u64().unwrap() as u8,
                    )
                } else {
                    Color::Ansi256(a[1].as_u64().unwrap() as u8)
                };
                style = match a[0].as_str().unwrap() {
                    "rgb" | "ansi256" => style.fg(color),
                    "bgRgb" | "bgAnsi256" => style.bg(color),
                    _ => style.underline_color(color),
                }
                .unwrap();
            }
        }
        assert_eq!(
            style.paint(case["text"].as_str().unwrap()),
            case["expected"].as_str().unwrap(),
            "case {case}"
        );
    }
    assert!(fixtures.len() > 1000);
}
#[test]
fn validation_and_nested_restoration() {
    for s in ["#12", "#g00", "256", "unknown", "#❤️"] {
        assert!(s.parse::<Color>().is_err(), "{s}");
    }
    assert_eq!("#abc".parse::<Color>().unwrap(), Color::Rgb(170, 187, 204));
    assert!(Style::new(ColorLevel::Basic).fg(Color::Basic(16)).is_err());
    assert!(Style::new(ColorLevel::Basic).named("not-a-style").is_err());
    let red = Style::new(ColorLevel::TrueColor).named("red").unwrap();
    let blue = Style::new(ColorLevel::TrueColor).named("blue").unwrap();
    assert_eq!(
        red.paint(format!("a {} c", blue.paint("b"))),
        "\x1b[31ma \x1b[34mb\x1b[39m\x1b[31m c\x1b[39m"
    );
}
