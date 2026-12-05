use crate::app_state::AppState;
use crate::item::explore_document;

fn render(source: &str) -> String {
    explore_document(source, &AppState::default()).render()
}

#[test]
fn document_renders_discovered_entities_without_source_gaps() {
    assert_eq!(
        render("\n\n  first.\n\n\n second.\n"),
        "\n\nfirst.\n\nsecond."
    );
}

#[test]
fn comments_render_once_from_discovered_comment_entities() {
    assert_eq!(
        render("value(X) :- first(X), % inline\n  % line\n second(X)."),
        "value(X) :-\n    first(X),  % inline\n    % line\n    second(X)."
    );
}

#[test]
fn vertical_inline_comments_integrate_through_the_buffer() {
    assert_eq!(
        render("first. % one\nsecond. % two"),
        "first.  % one\n\nsecond. % two"
    );
}

#[test]
fn vertical_comment_waits_for_covered_lines_or_eof() {
    let mut buffer = super::RenderBuffer::default();
    buffer.schedule_vertical([
        (13, "% one"),
        (14, "% two"),
        (15, "% three"),
        (16, "% four"),
    ]);
    buffer.push_block(13, "first\nsecond\nthird");

    assert!(buffer.lines.iter().all(|line| !line.text.contains('%')));

    assert_eq!(
        buffer.finish(),
        "first  % one\nsecond % two\nthird  % three\n       % four"
    );
}

#[test]
fn nearby_vertical_blocks_share_one_alignment_window() {
    assert_eq!(
        render(
            "a. % one\nlong. % two\nx.\ny.\nbb. % three\nlengthiest. % four\nz.\nw.\nq. % five\nwide. % six"
        ),
        "a.          % one\n\nlong.       % two\n\nx.\n\ny.\n\nbb.         % three\n\nlengthiest. % four\n\nz.\n\nw.\n\nq.          % five\n\nwide.       % six"
    );
}

#[test]
fn vertical_blocks_four_lines_apart_use_separate_alignment_windows() {
    assert_eq!(
        render("a. % one\nbb. % two\nx.\ny.\nz.\nlongest. % three\nq. % four"),
        "a.  % one\n\nbb. % two\n\nx.\n\ny.\n\nz.\n\nlongest. % three\n\nq.       % four"
    );
}

#[test]
fn free_standing_items_space_by_rendered_height() {
    assert_eq!(render("one.\ntwo."), "one.\n\ntwo.");
    assert_eq!(
        render("one(X) :- body(X).\ntwo(X) :- body(X)."),
        "one(X) :- body(X).\n\ntwo(X) :- body(X)."
    );
    assert_eq!(
        render("one(X) :- first(X), second(X).\ntwo(X) :- first(X), second(X)."),
        "one(X) :-\n    first(X),\n    second(X).\n\ntwo(X) :-\n    first(X),\n    second(X)."
    );
}

#[test]
fn predicate_groups_space_by_signature_and_multiline_members() {
    assert_eq!(
        render(
            "same(X) :- first(X).\nsame(X) :- second(X).\nsame(X,Y) :- first(X,Y).\nsame(X,Y) :- second(X,Y).\nother(X) :- first(X).\nother(X) :- second(X)."
        ),
        "same(X)   :- first(X).\nsame(X)   :- second(X).\n\nsame(X,Y) :- first(X,Y).\nsame(X,Y) :- second(X,Y).\n\n\nother(X) :- first(X).\nother(X) :- second(X)."
    );
}

#[test]
fn group_boundaries_have_two_blank_lines_around_free_standing_items() {
    assert_eq!(
        render(
            "before(X) :- first(X), second(X).\ngrouped(X) :- first(X).\ngrouped(X) :- second(X).\nafter(X) :- first(X), second(X)."
        ),
        "before(X) :-\n    first(X),\n    second(X).\n\n\ngrouped(X) :- first(X).\ngrouped(X) :- second(X).\n\n\nafter(X) :-\n    first(X),\n    second(X)."
    );
}

#[test]
fn initialization_groups_have_one_blank_line_between_them() {
    assert_eq!(
        render(
            ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value)."
        ),
        ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value)."
    );
}

#[test]
fn block_comments_have_one_blank_line_after_them() {
    assert_eq!(
        render("%heading\n%details\nfact."),
        "% heading\n% details\n\nfact."
    );
}

#[test]
fn blank_line_runs_are_capped_at_two() {
    assert_eq!(render("% first\n\n\n\n% second"), "% first\n\n\n% second");
}

#[test]
fn multiline_brackets_in_terms_use_first_newline_as_row_width() {
    assert_eq!(render("value([\na,b,c\n])."), "value([\n    a, b, c\n]).");
    assert_eq!(
        render("value([a,\nb,c])."),
        "value([\n    a,\n    b,\n    c\n])."
    );
    assert_eq!(
        render("value([a,b,\nc,d,e])."),
        "value([\n    a, b,\n    c, d,\n    e\n])."
    );
}

#[test]
fn multiline_brackets_format_from_inner_to_outer() {
    assert_eq!(
        render("value([outer({a,\nb}), second,\nthird])."),
        "value([\n    outer({\n        a,\n        b\n    }), second,\n    third\n])."
    );
}

#[test]
fn multiline_brackets_apply_to_predicate_heads_and_clauses() {
    assert_eq!(
        render("head(a,\nb) :- body([one,\ntwo])."),
        "head(\n    a,\n    b\n) :-\n    body([\n        one,\n        two\n    ])."
    );
}

#[test]
fn deeply_indented_multiline_conditionals_do_not_skew_bracket_offsets() {
    let source = "request_response(Stream) :-
        (   get_line_to_chars(Stream, Chars, []),
            phrase((\"GET /\",seq(Path),\" \",...), Chars) ->
            (   dif(Path, \"\"),
                path_file(Path, File) ->
                phrase(http_header(File), Response, File)
            ;   see_other_chars(Path, Response)
            )
        ;   true
        ).";

    assert!(render(source).contains("request_response(Stream) :-"));
}

#[test]
fn multiline_descendant_does_not_make_outer_bracket_multiline() {
    assert_eq!(
        render("head(a,\nb) :- body(\n[one,\ntwo])."),
        "head(\n    a,\n    b\n) :-\n    body(\n        [\n            one,\n            two\n        ]\n    )."
    );
}

#[test]
fn multiline_brackets_preserve_utf8_term_content() {
    assert_eq!(
        render("value([zażółć,\ngęślą])."),
        "value([\n    zażółć,\n    gęślą\n])."
    );
}

#[test]
fn multiline_bracket_formatting_is_idempotent() {
    let once = render("value([a,b,\nc,d,e]).");

    assert_eq!(render(&once), once);
}

#[test]
fn aligns_assignment_operators_and_numeric_values() {
    let once = render(
        "values :- A= 123,\nB = 2,\nC = 3,\n\n% Hi there!\n\nD = 4,\nEvening = 5,\nFour = 6.",
    );
    assert_eq!(
        once,
        "values :-\n    A       = 123,\n    B       =   2,\n    C       =   3,\n\n% Hi there!\n\n    D       =   4,\n    Evening =   5,\n    Four    =   6."
    );
    assert_eq!(render(&once), once);
}

#[test]
fn aligns_hash_equals_as_one_operator() {
    assert_eq!(
        render("houses :- England #= Red,\nSpain #= Dog,\nUkraine #= Tea."),
        "houses :-\n    England #= Red,\n    Spain   #= Dog,\n    Ukraine #= Tea."
    );
}

#[test]
fn assignment_alignment_does_not_modify_comment_prose() {
    assert_eq!(
        render(
            "%! predicate(+Input) is det.\n%\n% This is documentation.\n% The stream is closed."
        ),
        "%! predicate(+Input) is det.\n%\n% This is documentation.\n% The stream is closed."
    );
    assert_eq!(
        render("/* This is documentation.\n   The stream is closed. */"),
        "/* This is documentation.\n   The stream is closed. */"
    );
}

#[test]
fn aligns_dictionary_values() {
    assert_eq!(
        render("value :- ST = #{\nstep: 0,\nhistory: [],\ncurrent: none,\nlogged: false\n}."),
        "value :-\n    ST = #{\n        step:    0,\n        history: [],\n        current: none,\n        logged:  false\n    }."
    );
}

#[test]
fn assignment_alignment_is_separate_by_operator_type() {
    assert_eq!(
        render("value :- One is 1,\nSeven is 9,\nshort-item,\nlonger-value."),
        "value :-\n    One   is 1,\n    Seven is 9,\n    short-  item,\n    longer- value."
    );
}

#[test]
fn assignment_alignment_requires_matching_indentation() {
    assert_eq!(
        render("value :- inline(#{long_key: value}),\nDict = #{\na: one,\nb: two\n}."),
        "value :-\n    inline(#{long_key: value}),\n    Dict = #{\n        a: one,\n        b: two\n    }."
    );
}

#[test]
fn vertical_comment_waits_until_entity_suffixes_are_rendered() {
    let mut buffer = super::RenderBuffer::default();
    buffer.schedule_vertical([(1, "% one"), (2, "% two")]);
    buffer.push_block(1, "first");
    buffer.append_to_last_line(",");
    buffer.push_block(2, "second");
    buffer.append_to_last_line(".");
    buffer.complete_through(2);

    assert_eq!(buffer.finish(), "first,  % one\nsecond. % two");
}

#[test]
fn rendering_is_idempotent_after_rediscovery() {
    let once = render("\n value(X) :- first(X), % inline\n second(X).\n");
    assert_eq!(render(&once), once);
}

#[test]
fn whitespace_only_lines_render_as_void_space() {
    assert_eq!(render("first.\n   \nsecond."), "first.\n\nsecond.");
}

#[test]
fn void_space_does_not_duplicate_preserved_string_content() {
    let mut buffer = super::RenderBuffer::default();
    buffer.push_clause(1, "format(\"\ncontent\n\n\", []).");
    buffer.push_void(3);

    assert_eq!(buffer.finish(), "    format(\"\ncontent\n\n\", []).");
}
