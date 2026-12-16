# Tintline

Add colour to Rust programs and shell output. Chain styles, nest colours, and format multiline text without leaving the following line styled.

```sh
cargo install --git https://github.com/Mohamedajab/tintline --locked
tintline --style bold,green "Build passed"
tintline --color truecolor --fg '#55aaff' "Release ready"
```

With no text arguments, Tintline reads stdin. Redirected output is plain unless you explicitly enable colour. Existing escape sequences in the input are preserved: this is a styling tool, not a sanitizer.

```sh
printf 'one\ntwo\n' | tintline --style cyan
tintline --color basic --style bold,green "Build passed" | frostshot --language ansi -o status.svg
```

## Rust library

```toml
[dependencies]
tintline = { git = "https://github.com/Mohamedajab/tintline", default-features = false }
```

```rust
use tintline::{Color, ColorLevel, Style};

let label = Style::new(ColorLevel::TrueColor)
    .bold()
    .fg(Color::Rgb(85, 170, 255))
    .unwrap();
println!("{}", label.paint("Build passed"));
```

The library has no external dependencies when the `cli` feature is disabled. `Style::paint` returns a String and never writes to a stream. Choose `ColorLevel` yourself or call `ColorLevel::from_environment(stream.is_terminal())` for the stream you use.

## Controls

- `--style bold,green`: comma-separated Chalk-style names. Includes basic and bright foreground/background colours, bold, dim, italic, underline variants, inverse, hidden, strikethrough, overline, reset, and visible.
- `--fg` / `--bg`: named colour, palette index `0`–`255`, `#RGB`, or `#RRGGBB`.
- `--color auto|never|basic|ansi256|truecolor`: choose capability. RGB colours are reduced for smaller palettes.
- `--no-newline`: don't add a trailing newline to text arguments.

Auto mode honors `FORCE_COLOR` first (`0`/`1`/`2`/`3`), then non-empty `NO_COLOR`, then whether stdout is a terminal. `TERM=dumb` disables colour; `COLORTERM=truecolor` and `TERM=*-256color` select richer palettes. Explicit `--color` takes priority over the environment. The library does not change Windows console modes; use an ANSI-capable terminal.

## Checks and scope

2,944 saved comparisons against Chalk cover colour levels 0–3, named style chains, palette conversion, embedded closing codes, Unicode, LF and CRLF. The generator records the upstream revision in `tools/generate-fixtures.mjs`. Rust tests don't need Node. CLI tests cover redirection, override precedence, and invalid input.

This is a Rust API for the core styling behavior, rather than a drop-in JavaScript API. It does not implement JavaScript argument coercion, tagged templates, or Chalk's full terminal-vendor detection. Stdin is buffered and limited to 16 MiB. Terminal support determines whether italics, underline variants and underline colours are visible.

```sh
cargo test --locked
cargo test --locked --no-default-features
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Related tools

[Spinlane](https://github.com/Mohamedajab/spinlane) adds progress spinners. [Frostshot](https://github.com/Mohamedajab/frostshot) makes images from code and terminal output. [pretty-ms-rs](https://github.com/Mohamedajab/pretty-ms-rs) and [pretty-bytes-rs](https://github.com/Mohamedajab/pretty-bytes-rs) format durations and sizes.

MIT licensed. Required copyright and license terms are in [LICENSE](LICENSE).
