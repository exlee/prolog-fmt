//! Prolog formatter as a library. The binary in main.rs is a thin CLI over it.

mod app_state;
pub mod cli;
mod item;
mod render;

use app_state::AppState;
use item::{ExploreOptions, explore_document_with_options};

/// Formats Prolog source. `swi` turns on SWI-Prolog syntax extensions.
/// The result always ends with a newline.
pub fn format(source: &str, swi: bool) -> String {
    let state = AppState::default();
    let document = explore_document_with_options(source, ExploreOptions { swi }, &state);
    let mut formatted = document.render();
    if !formatted.ends_with('\n') {
        formatted.push('\n');
    }
    formatted
}

#[cfg(test)]
mod lib_tests {
    use super::format;

    #[test]
    fn format_is_idempotent() {
        let source = "foo(X):-bar(X),baz(X).\nfoo(a).\n";
        let once = format(source, false);
        assert_eq!(format(&once, false), once);
    }

    #[test]
    fn format_ends_with_newline() {
        assert!(format("a.", false).ends_with('\n'));
    }
}
