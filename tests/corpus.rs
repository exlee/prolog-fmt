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
        let cases = match parse_fixture(&fixture_path, &source) {
            Ok(cases) => cases,
            Err(error) => {
                failures.push(error);
                continue;
            }
        };

        for (index, (input, expected)) in cases.into_iter().enumerate() {
            let case = index + 1;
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
                    "{fixture} case {case}: formatter failed:\n{}",
                    String::from_utf8_lossy(&result.stderr)
                ));
            } else if result.stdout != expected.as_bytes() {
                failures.push(format!(
                    "{fixture} case {case}: output mismatch\n--- expected\n{}\n+++ actual\n{}",
                    expected,
                    String::from_utf8_lossy(&result.stdout),
                ));
            }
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
) -> Result<Vec<(&'source str, &'source str)>, String> {
    let mut cases = Vec::new();
    let mut cursor = 0;
    while let Some(input_marker) = marker_range(&source[cursor..], "% <<<") {
        let input_start = cursor + input_marker.end;
        let output_marker = marker_range(&source[input_start..], "% >>>").ok_or_else(|| {
            format!(
                "{} case {}: missing `% >>>` marker",
                path.display(),
                cases.len() + 1
            )
        })?;
        let next_input = marker_range(&source[input_start..], "% <<<");
        if next_input.is_some_and(|marker| marker.start < output_marker.start) {
            return Err(format!(
                "{} case {}: next `% <<<` precedes `% >>>`",
                path.display(),
                cases.len() + 1
            ));
        }
        let output_start = input_start + output_marker.end;
        let separator = marker_range(&source[output_start..], "% |||");
        let next_input = marker_range(&source[output_start..], "% <<<");
        let output_end = match (&separator, &next_input) {
            (Some(separator), Some(next_input)) => {
                output_start + separator.start.min(next_input.start)
            }
            (Some(separator), None) => output_start + separator.start,
            (None, Some(next_input)) => output_start + next_input.start,
            (None, None) => source.len(),
        };
        cases.push((
            &source[input_start..input_start + output_marker.start],
            &source[output_start..output_end],
        ));

        cursor = match (separator, next_input) {
            (Some(separator), Some(next_input)) if separator.start < next_input.start => {
                output_start + separator.end
            }
            (_, Some(next_input)) => output_start + next_input.start,
            (Some(separator), None) => output_start + separator.end,
            (None, None) => source.len(),
        };
    }
    if cases.is_empty() {
        return Err(format!("{}: missing `% <<<` marker", path.display()));
    }
    Ok(cases)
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
        vec![("input.\n", "output.\n")]
    );
    assert_eq!(
        parse_fixture(path, without_trailer).unwrap(),
        vec![("input.\n", "output.\n")]
    );
}

#[test]
fn fixture_parser_supports_multiple_cases_with_or_without_separators() {
    let path = Path::new("example.pl");
    let with_separator = "\
% notes
% <<<
input one.
% >>>
output one.
% |||
% notes for the next case
% <<<
input two.
% >>>
output two.
";
    let without_separator = "\
% <<<
input one.
% >>>
output one.
% <<<
input two.
% >>>
output two.
";
    let expected = vec![
        ("input one.\n", "output one.\n"),
        ("input two.\n", "output two.\n"),
    ];

    assert_eq!(parse_fixture(path, with_separator).unwrap(), expected);
    assert_eq!(parse_fixture(path, without_separator).unwrap(), expected);
}
