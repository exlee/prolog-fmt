use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[test]
fn formatter_matches_corpus() {
    let corpus = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("corpus");
    let mut fixtures: Vec<_> = fs::read_dir(&corpus)
        .expect("read corpus directory")
        .map(|entry| entry.expect("read corpus entry").path())
        .filter(|path| {
            path.extension()
                .and_then(|extension| extension.to_str())
                .is_some_and(|extension| extension == "pl")
        })
        .collect();
    fixtures.sort();
    assert!(!fixtures.is_empty(), "corpus contains no *.pl fixtures");

    let mut failures = Vec::new();
    for fixture_path in fixtures {
        let fixture = fixture_path
            .file_name()
            .and_then(|name| name.to_str())
            .expect("UTF-8 corpus fixture name");
        let source = fs::read_to_string(&fixture_path).expect("read corpus fixture");
        let (input, expected) = match parse_fixture(&fixture_path, &source) {
            Ok(sections) => sections,
            Err(error) => {
                failures.push(error);
                continue;
            }
        };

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
            .write_all(input.as_bytes())
            .expect("write formatter stdin");
        let result = child.wait_with_output().expect("wait for prolog-fmt");
        if !result.status.success() {
            failures.push(format!(
                "{fixture}: formatter failed:\n{}",
                String::from_utf8_lossy(&result.stderr)
            ));
        } else if result.stdout != expected.as_bytes() {
            failures.push(format!(
                "{fixture}: output mismatch\n--- expected\n{}\n+++ actual\n{}",
                expected,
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

fn parse_fixture<'source>(
    path: &Path,
    source: &'source str,
) -> Result<(&'source str, &'source str), String> {
    let input_marker = marker_end(source, "% <<<")
        .ok_or_else(|| format!("{}: missing `% <<<` marker", path.display()))?;
    let output_marker = marker_range(source, "% >>>")
        .ok_or_else(|| format!("{}: missing `% >>>` marker", path.display()))?;
    if output_marker.start < input_marker {
        return Err(format!("{}: `% >>>` precedes `% <<<`", path.display()));
    }
    let expected_end = marker_range(&source[output_marker.end..], "% |||")
        .map_or(source.len(), |marker| output_marker.end + marker.start);

    Ok((
        &source[input_marker..output_marker.start],
        &source[output_marker.end..expected_end],
    ))
}

fn marker_end(source: &str, marker: &str) -> Option<usize> {
    marker_range(source, marker).map(|range| range.end)
}

fn marker_range(source: &str, marker: &str) -> Option<std::ops::Range<usize>> {
    let mut offset = 0;
    for line in source.split_inclusive('\n') {
        if line.trim_end_matches(['\r', '\n']) == marker {
            return Some(offset..offset + line.len());
        }
        offset += line.len();
    }
    None
}

#[test]
fn fixture_parser_ignores_preamble_and_optional_trailer() {
    let path = Path::new("example.pl");
    let with_trailer = "% notes\n% <<<\ninput.\n% >>>\noutput.\n% |||\n% ignored trailing notes\n";
    let without_trailer = "% <<<\ninput.\n% >>>\noutput.\n";

    assert_eq!(
        parse_fixture(path, with_trailer).unwrap(),
        ("input.\n", "output.\n")
    );
    assert_eq!(
        parse_fixture(path, without_trailer).unwrap(),
        ("input.\n", "output.\n")
    );
}
