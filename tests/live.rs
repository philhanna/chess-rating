//! System tests that run the binary against the real services.
//!
//! They need network access and a configuration file, so they are ignored by
//! default. Run them with `cargo test -- --ignored`.

use std::process::{Command, Output};

/// Runs the built `rating` binary.
fn rating(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rating"))
        .args(args)
        .output()
        .unwrap()
}

/// Asserts success and returns standard output.
fn stdout(args: &[&str]) -> String {
    let output = rating(args);
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

#[test]
#[ignore = "needs network access"]
fn unknown_players_have_no_ratings() {
    for flag in ["--uscf", "--lichess", "--chess"] {
        let output = stdout(&["zzyzx-no-such-player-qq", flag]);

        assert!(output.contains("No ratings found"), "{flag}: {output}");
    }
}

#[test]
#[ignore = "needs network access"]
fn known_players_are_found() {
    for (flag, player, name) in [
        ("--fide", "1503014", "Magnus"),
        ("--lichess", "DrNykterstein", "DrNykterstein"),
        ("--chess", "magnuscarlsen", "magnuscarlsen"),
        ("--uscf", "12910923", "12910923"),
    ] {
        let output = stdout(&[flag, player, "--verbose"]);

        assert!(output.contains(name), "{flag}: {output}");
    }
}
