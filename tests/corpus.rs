use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[test]
fn formatter_matches_corpus() {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let fixtures: Vec<_> = fs::read_dir(&corpus)
        .expect("read corpus directory")
        .map(|entry| entry.expect("read corpus entry").path())
        .collect();
    let mut inputs: Vec<_> = fixtures
        .iter()
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".in.pl"))
        })
        .cloned()
        .collect();
    inputs.sort();
    assert!(!inputs.is_empty(), "corpus contains no *.in.pl fixtures");

    let mut failures = Vec::new();
    for output_path in fixtures.iter().filter(|path| {
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(".out.pl"))
    }) {
        let fixture = output_path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 corpus fixture name")
            .strip_suffix(".out.pl")
            .expect("output fixture suffix");
        if !corpus.join(format!("{fixture}.in.pl")).is_file() {
            failures.push(format!("{fixture}: output fixture has no matching input"));
        }
    }
    for input_path in inputs {
        let fixture = input_path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 corpus fixture name")
            .strip_suffix(".in.pl")
            .expect("input fixture suffix");
        let output_path = corpus.join(format!("{fixture}.out.pl"));
        let input = fs::read(&input_path).expect("read corpus input");
        let expected = fs::read(&output_path)
            .unwrap_or_else(|error| panic!("read {}: {error}", output_path.display()));

        let mut child = Command::new(env!("CARGO_BIN_EXE_prolog-fmt"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("run prolog-fmt");
        child
            .stdin
            .take()
            .expect("formatter stdin")
            .write_all(&input)
            .expect("write formatter stdin");
        let result = child.wait_with_output().expect("wait for prolog-fmt");
        if !result.status.success() {
            failures.push(format!(
                "{fixture}: formatter failed:\n{}",
                String::from_utf8_lossy(&result.stderr)
            ));
        } else if result.stdout != expected {
            failures.push(format!(
                "{fixture}: output mismatch\n--- expected\n{}\n+++ actual\n{}",
                String::from_utf8_lossy(&expected),
                String::from_utf8_lossy(&result.stdout),
            ));
        }
    }

    assert!(
        failures.is_empty(),
        "corpus failures:\n\n{}",
        failures.join("\n\n")
    );
}
