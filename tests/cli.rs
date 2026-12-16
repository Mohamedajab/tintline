#![cfg(feature = "cli")]
use std::process::Command;
#[test]
fn explicit_and_environment_color_policy() {
    let bin = env!("CARGO_BIN_EXE_tintline");
    for (args, force, no_color, expected) in [
        (
            vec!["--style", "bold,green", "ready"],
            None,
            None,
            "ready\n",
        ),
        (
            vec!["--color", "basic", "--style", "red", "ready"],
            None,
            None,
            "\x1b[31mready\x1b[39m\n",
        ),
        (
            vec!["--style", "red", "ready"],
            Some("1"),
            Some("1"),
            "\x1b[31mready\x1b[39m\n",
        ),
        (vec!["--style", "red", "ready"], None, Some("1"), "ready\n"),
        (
            vec!["--color", "never", "--style", "red", "ready"],
            Some("3"),
            None,
            "ready\n",
        ),
    ] {
        let mut cmd = Command::new(bin);
        cmd.args(args)
            .env_remove("FORCE_COLOR")
            .env_remove("NO_COLOR");
        if let Some(value) = force {
            cmd.env("FORCE_COLOR", value);
        }
        if let Some(value) = no_color {
            cmd.env("NO_COLOR", value);
        }
        let o = cmd.output().unwrap();
        assert!(o.status.success());
        assert_eq!(String::from_utf8(o.stdout).unwrap(), expected);
    }
    let o = Command::new(bin)
        .args(["--style", "nonsense", "bad"])
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
}
