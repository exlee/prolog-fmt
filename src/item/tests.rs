use super::*;

fn explore_document(source: &str) -> Document<'_> {
    super::explore_document(source, &AppState::default())
}

fn explore_document_with_options(source: &str, options: ExploreOptions) -> Document<'_> {
    super::explore_document_with_options(source, options, &AppState::default())
}

#[test]
fn builds_document_entries_and_groups_without_comments_affecting_structure() {
    let document = explore_document(
        "person(alice).\nperson(bob).\n% break\nperson(carol).\nperson(dan).\nother(x).",
    );

    assert_eq!(
        document
            .entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Group(_)))
            .count(),
        3
    );
    let Some(Entry::Group(Group::Split(group))) = document
        .entries
        .iter()
        .find(|entry| matches!(entry, Entry::Group(Group::Split(_))))
    else {
        panic!("separated matching facts need continuous groups before they can split")
    };
    assert_eq!(group.groups.len(), 2);
}

#[test]
fn discovers_hashbang_on_first_three_lines_as_unformatted_item() {
    let source = "\n#!/usr/bin/env  swipl --on-error=halt  \n\n:- initialization(main, main).";
    let document = explore_document(source);
    let items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => Some(item),
            _ => None,
        })
        .collect();

    let Item::Hashbang(hashbang) = items[0].as_ref() else {
        panic!("expected hashbang")
    };
    assert_eq!(hashbang.source, "#!/usr/bin/env  swipl --on-error=halt  ");
    assert_eq!(hashbang.span.start_line, 2);
    assert!(matches!(items[1].as_ref(), Item::Initialization(_)));
}

#[test]
fn does_not_discover_hashbang_after_line_three() {
    let document = explore_document("\n\n\n#!/usr/bin/env swipl\n:- initialization(main, main).");

    assert!(document.entries.iter().all(
        |entry| !matches!(entry, Entry::Item(item) if matches!(item.as_ref(), Item::Hashbang(_)))
    ));
}

#[test]
fn group_always_contains_at_least_two_items() {
    let document = explore_document("person(alice).\nother(bob).");

    assert!(
        document
            .entries
            .iter()
            .all(|entry| !matches!(entry, Entry::Group(_)))
    );
}

#[test]
fn groups_reference_existing_item_entities() {
    let document = explore_document("person(alice).\nperson(bob).");
    let items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => Some(item),
            _ => None,
        })
        .collect();
    let group = document.entries.iter().find_map(|entry| match entry {
        Entry::Group(Group::Continuous(group)) => Some(group),
        _ => None,
    });

    let group = group.expect("continuous group");
    assert!(Arc::ptr_eq(items[0], &group.items[0]));
    assert!(Arc::ptr_eq(items[1], &group.items[1]));
}

#[test]
fn groups_matching_predicates() {
    let document = explore_document("person(X) :- human(X).\nperson(X) :- active(X).");

    assert!(
        document
            .entries
            .iter()
            .any(|entry| matches!(entry, Entry::Group(Group::Continuous(_))))
    );
}

#[test]
fn grouped_single_clause_predicates_render_inline_without_spacing() {
    let document = explore_document("page(P) :- anon_page(P).\npage(P) :- auth_page(P).");

    assert_eq!(
        document.render(),
        "page(P) :- anon_page(P).\npage(P) :- auth_page(P)."
    );
}

#[test]
fn predicate_group_spacing_depends_on_adjacent_members() {
    let document = explore_document(
        "value(X, 1) :- first(X).\n\nvalue(X, 2) :- second(X).\nvalue(X, _) :- third(X), fallback(X).",
    );

    assert_eq!(
        document.render(),
        "value(X, 1) :- first(X).\nvalue(X, 2) :- second(X).\n\nvalue(X, _) :-\n    third(X),\n    fallback(X)."
    );
}

#[test]
fn bridged_predicate_groups_preserve_void_space_groups() {
    let document = explore_document("value(X) :- first(X).\n\n\nvalue(X) :- second(X).");
    let groups: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Group(Group::Continuous(group)) => Some(group),
            _ => None,
        })
        .collect();

    assert_eq!(groups.len(), 2);
    assert!(
        groups
            .iter()
            .any(|group| matches!(group.items[0].as_ref(), Item::Predicate(_)))
    );
    assert!(groups.iter().any(|group| matches!(
        group.items[0].as_ref(),
        Item::Whitespace(Whitespace::VoidSpace(_))
    )));
}

#[test]
fn multiline_single_clause_predicate_stays_multiline() {
    let document = explore_document("value(X) :- body([one,\ntwo]).");

    assert_eq!(
        document.render(),
        "value(X) :-\n    body([\n        one,\n        two\n    ])."
    );
}

#[test]
fn predicate_bodies_preserve_at_most_one_blank_line() {
    let document = explore_document("main :-\n    one,\n\n\n    two,\n\n\n    three.");

    assert_eq!(
        document.render(),
        "main :-\n    one,\n\n    two,\n\n    three."
    );
}

#[test]
fn missing_terminator_compacts_top_level_clause_whitespace() {
    let document = explore_document(
        "likes(Person, Food) :-\n    likes_food(Person, Food),\n    good_for_health(Food)\nhates(Person, Thing) :-\n    dislikes(Person, Thing),\n    dangerous(Thing),\n    not_allowed(Person, Thing).",
    );

    assert_eq!(
        document.render(),
        "likes(Person, Food) :-\n    likes_food(Person, Food),\n    good_for_health(Food) hates(Person, Thing) :- dislikes(Person, Thing),\n    dangerous(Thing),\n    not_allowed(Person, Thing)."
    );
}

#[test]
fn missing_terminator_does_not_restore_compacted_void_space() {
    let document = explore_document(
        "first :-
    one,
    second

:- alpha, beta.",
    );

    assert_eq!(
        document.render(),
        "first :-
    one,
    second :- alpha,
    beta."
    );
}

#[test]
fn groups_continuous_initialization_items() {
    let document = explore_document(
        ":- use_module(a).\n:- use_module(b).\n\n:- initialization(main).\n:- setting(value).",
    );
    let groups: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Group(Group::Continuous(group)) => Some(group),
            _ => None,
        })
        .collect();

    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0].items.len(), 2);
    assert_eq!(groups[1].items.len(), 2);
    assert!(
        document
            .entries
            .iter()
            .all(|entry| !matches!(entry, Entry::Group(Group::Split(_))))
    );
}

#[test]
fn distinguishes_initialization_calls_from_declarations() {
    let document = explore_document(":- use_module(a).\n:- dynamic foo/1, bar/2.");
    let initializations: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => match item.as_ref() {
                Item::Initialization(initialization) => Some(initialization),
                _ => None,
            },
            _ => None,
        })
        .collect();

    assert!(matches!(initializations[0].kind, InitializationKind::Call));
    assert!(matches!(
        &initializations[1].kind,
        InitializationKind::Declaration { name, declarations }
            if *name == "dynamic" && *declarations == ["foo/1", "bar/2"]
    ));
}

#[test]
fn renders_single_declaration_inline_and_multiple_declarations_multiline() {
    let document = explore_document(
        ":- dynamic foo/1.\n:- chr_constraint state/1, transition/2, action(pair(A, B)).",
    );

    assert_eq!(
        document.render(),
        ":- dynamic foo/1.\n:- chr_constraint\n     state/1,\n     transition/2,\n     action(pair(A, B))."
    );
}

#[test]
fn trailing_inline_comments_do_not_split_fact_group() {
    let source = (1..=9)
        .map(|number| format!("anon_page(page_{number}). % /{number}\n"))
        .collect::<String>();
    let document = explore_document(&source);

    let group = document.entries.iter().find_map(|entry| match entry {
        Entry::Group(Group::Continuous(group)) => Some(group),
        _ => None,
    });
    let vertical = document.entries.iter().find_map(|entry| match entry {
        Entry::Comment(comment) => match comment.as_ref() {
            Comment::Vertical(comment) => Some(comment),
            _ => None,
        },
        _ => None,
    });

    assert_eq!(group.expect("continuous fact group").items.len(), 9);
    assert_eq!(vertical.expect("vertical inline comment").comments.len(), 9);
}

#[test]
fn refines_predicates_recursively() {
    let document = explore_document(
        "regular(X) :- value(X).\nsingle(X) => value(X).\nsentence --> noun.\nkept(X) ==> body(X).\nremove(X) <=> body(X).\nnegated(X) <=> \\+ body(X).\nkeep(X) \\ remove(X) <=> body(X).",
    );
    let items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => Some(item.label()),
            _ => None,
        })
        .collect();

    assert_eq!(
        items,
        [
            "regular predicate",
            "regular predicate",
            "DCG predicate",
            "one-sided CHR rule",
            "simplification CHR rule",
            "simplification CHR rule",
            "simpagation CHR rule"
        ]
    );
}

#[test]
fn splits_regular_predicate_into_top_level_clauses() {
    let document = explore_document(
        "route(X) :- first(X, pair(a, b)), (guard(X); fallback(X)), ready(X) -> go(X); stop(X).",
    );
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };

    assert!(!predicate.tainted);
    assert_eq!(
        predicate
            .clauses
            .iter()
            .map(|clause| clause.source)
            .collect::<Vec<_>>(),
        [
            "first(X, pair(a, b))",
            "(guard(X); fallback(X))",
            "ready(X) -> go(X); stop(X)"
        ]
    );
    assert!(predicate.clauses[2].conditional.is_some());
}

#[test]
fn conditional_is_one_clause_and_formats_from_arrow_newline() {
    let compact = explore_document("value(X) :- a(X) -> b(X) ; c(X).");
    let multiline = explore_document("value(X) :- a(X) ->\n b(X) ; c(X).");

    assert_eq!(compact.render(), "value(X) :- a(X) -> b(X) ; c(X).");
    assert_eq!(
        multiline.render(),
        "value(X) :-\n    a(X)\n    -> b(X)\n    ;  c(X)."
    );
    let Entry::Item(item) = &multiline.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };
    assert_eq!(predicate.clauses.len(), 1);
    assert!(
        predicate.clauses[0]
            .conditional
            .as_ref()
            .expect("conditional clause")
            .multiline
    );
    let rendered = multiline.render();
    assert_eq!(explore_document(&rendered).render(), rendered);
}

#[test]
fn discovers_parenthesized_semicolon_clause() {
    let source = "predicate :-
(   rule(C,R) ->
    Ds = RDs,
    Rs = [R | RRs],
    OCs = ROCs
;   C = (handler _) ->
    format('CHR compiler WARNING: ~w.\\n',[C]),
    format('    `--> SICStus compatibility: ignoring handler/1 declaration.\\n',[]),
    Ds = RDs
;   C = (:- chr_option(OptionName,OptionValue)) ->
    handle_option(OptionName,OptionValue)
;   Ds = RDs,
    OCs = [C|ROCs]
),
next.";
    let document = explore_document(source);
    let clause = document.entries.iter().find_map(|entry| match entry {
        Entry::Item(item) => match item.as_ref() {
            Item::Predicate(Predicate::Regular(predicate)) => predicate.clauses.first(),
            _ => None,
        },
        _ => None,
    });

    assert!(
        clause
            .expect("predicate clause")
            .parenthesized_semicolon
            .is_some()
    );
    assert_eq!(
        document.render(),
        "predicate :-
    (  rule(C,R) ->
       Ds = RDs,
       Rs = [R | RRs],
       OCs = ROCs
    ;  C = (handler _) ->
       format('CHR compiler WARNING: ~w.\\n',[C]),
       format('    `--> SICStus compatibility: ignoring handler/1 declaration.\\n',[]),
       Ds = RDs
    ;  C = (:- chr_option(OptionName,OptionValue)) ->
       handle_option(OptionName,OptionValue)
    ;  Ds = RDs,
       OCs = [C|ROCs]
    ),
    next."
    );
}

#[test]
fn multiline_disjunction_is_one_clause_and_aligns_from_user_breaks() {
    let first = explore_document("test :- hello, one\n; two ; three ; four, end, is, near.");
    let second = explore_document("test :- hello, one ; two\n; three\n; four, end.");
    let trailing = explore_document("test :- hello, one ; two\n; three\n; four, end,\nis, near.");

    assert_eq!(
        first.render(),
        "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end, is, near."
    );
    assert_eq!(
        second.render(),
        "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end."
    );
    assert_eq!(
        trailing.render(),
        "test :-\n    hello, one\n           ; two\n           ; three\n           ; four,\n           end,\n           is, near."
    );
    let Entry::Item(item) = &first.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };
    assert_eq!(predicate.clauses.len(), 1);
    assert!(predicate.clauses[0].disjunction.is_some());
    let rendered = trailing.render();
    assert_eq!(explore_document(&rendered).render(), rendered);
}

#[test]
fn multiline_disjunction_after_semicolon_stays_inline_with_predicate_head() {
    let document = explore_document("test2 :- a ;\n         b ; c ; d ; e, f, g.");

    assert_eq!(
        document.render(),
        "test2 :- a\n         ; b\n         ; c\n         ; d\n         ; e, f, g."
    );
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };
    assert_eq!(predicate.clauses.len(), 1);
    assert!(
        predicate.clauses[0]
            .disjunction
            .as_ref()
            .expect("disjunction clause")
            .inline_with_head
    );
    let rendered = document.render();
    assert_eq!(explore_document(&rendered).render(), rendered);
}

#[test]
fn splits_and_formats_chr_rules_with_vertical_pipe() {
    assert_eq!(
            explore_document(
                "kept(X) ==> guard(X) | first(X), second(X).\nremove(X) <=> body(X).\nkeep(X) \\ remove(X) <=> guard(X) | body(X)."
            )
            .render(),
            "kept(X) ==>\n    guard(X)\n    | first(X),\n    second(X).\n\nremove(X) <=> body(X).\n\nkeep(X) \\ remove(X) <=>\n    guard(X)\n    | body(X)."
        );
}

#[test]
fn single_clause_chr_rules_render_inline() {
    let document = explore_document(
        "state(S) <=> true.
visit(P) ==> transition(P).
keep(X) \\ remove(X) <=> updated(X).",
    );

    assert_eq!(
        document.render(),
        "state(S) <=> true.

visit(P) ==> transition(P).

keep(X) \\ remove(X) <=> updated(X)."
    );
}

#[test]
fn chr_clause_splitters_only_apply_at_top_level() {
    let document =
        explore_document("rule(X) ==> member(X, [head|tail]), call((left(X) | right(X))).");
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(rule))) = item.as_ref() else {
        panic!("expected one-sided CHR rule")
    };

    assert!(!rule.tainted);
    assert_eq!(rule.clauses.len(), 2);
    assert_eq!(rule.clauses[0].source, "member(X, [head|tail])");
    assert_eq!(rule.clauses[1].source, "call((left(X) | right(X)))");
}

#[test]
fn taints_unbalanced_chr_rule_without_exposing_clauses() {
    let document = explore_document("broken(X) ==> guard(X) | body((X).");
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::CHR(CHRPredicate::OneSided(rule))) = item.as_ref() else {
        panic!("expected one-sided CHR rule")
    };

    assert!(rule.tainted);
    assert!(rule.clauses.is_empty());
    assert_eq!(document.render(), "broken(X) ==> guard(X) | body((X).");
}

#[test]
fn ignores_clause_operators_in_quotes_and_comments() {
    let document =
        explore_document("value(X) :- text('a,b;->'), first(X), % ignored , ; ->\n second(X).");
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };

    assert_eq!(predicate.clauses.len(), 3);
    assert_eq!(predicate.clauses[0].source, "text('a,b;->')");
    assert_eq!(predicate.clauses[2].source, "second(X)");
    assert!(document.entries.iter().any(|entry| {
        matches!(
            entry,
            Entry::Comment(comment)
                if matches!(comment.as_ref(), Comment::Inline(comment) if comment.source == "% ignored , ; ->")
        )
    }));
}

#[test]
fn taints_unbalanced_regular_predicate_without_exposing_clauses() {
    let document = explore_document("broken(X) :- first(X), second((X).\nhealthy.");
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Predicate(Predicate::Regular(predicate)) = item.as_ref() else {
        panic!("expected regular predicate")
    };

    assert!(predicate.tainted);
    assert!(predicate.clauses.is_empty());
    assert_eq!(
        document
            .entries
            .iter()
            .filter(|entry| matches!(entry, Entry::Item(_)))
            .count(),
        2
    );
}

#[test]
fn discovers_comments_in_later_pass() {
    let document = explore_document("% line\nvalue. % inline\n/* vertical */");
    let labels: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Comment(comment) => Some(comment.label()),
            _ => None,
        })
        .collect();

    assert_eq!(labels, ["line", "inline", "line"]);
}

#[test]
fn composite_comments_reference_primitive_comments() {
    let document = explore_document("a. % first\nb. % second\n% line one\n% line two\n");

    let vertical = document.entries.iter().find_map(|entry| match entry {
        Entry::Comment(comment) => match comment.as_ref() {
            Comment::Vertical(comment) => Some(comment),
            _ => None,
        },
        _ => None,
    });
    let block = document.entries.iter().find_map(|entry| match entry {
        Entry::Comment(comment) => match comment.as_ref() {
            Comment::Block(comment) => Some(comment),
            _ => None,
        },
        _ => None,
    });

    assert_eq!(vertical.expect("vertical comment").comments.len(), 2);
    assert_eq!(block.expect("block comment").comments.len(), 2);
}

#[test]
fn block_comment_renders_members_and_moves_indented_markers() {
    let document = explore_document("%portray(s(S,L,V,H)) :- \n  %format(\"Step: ~d\", [S]).");

    assert_eq!(
        document.render(),
        "% portray(s(S,L,V,H)) :- \n% format(\"Step: ~d\", [S])."
    );
}

#[test]
fn comment_blocks_expand_drawing_markers_to_the_longest_line() {
    let document = explore_document(
        "% =\n% Hello !!!\n% =\n\n% % %\n% Hello !!!\n% % %\n\n% |\n% Hello !!!\n% |\n\n% Long text\n% /\n% :\n% .",
    );

    assert_eq!(
        document.render(),
        "% =========\n% Hello !!!\n% =========\n\n% % %\n% Hello !!!\n% % %\n\n% |\n% Hello !!!\n% |\n\n% Long text\n% /\n% :\n% ."
    );
}

#[test]
fn vertical_comments_expand_drawing_markers_to_the_longest_comment() {
    let document = explore_document("first. % =\nsecond. % Hello !!!\nthird. % =");

    assert_eq!(
        document.render(),
        "first.  % =========\n\nsecond. % Hello !!!\n\nthird.  % ========="
    );
}

#[test]
fn standalone_line_comment_keeps_placement() {
    let document = explore_document("  %explanation");

    assert_eq!(document.render(), "  % explanation");
}

#[test]
fn top_level_comments_have_one_blank_line_between_code() {
    let document =
        explore_document("before :- one, two.\n% heading\nafter :-\n    three,\n    four.");

    assert_eq!(
        document.render(),
        "before :-\n    one,\n    two.\n\n% heading\n\nafter :-\n    three,\n    four."
    );
}

#[test]
fn inline_comment_ensures_space_after_marker() {
    let document = explore_document("fact. %explanation");

    assert_eq!(document.render(), "fact. % explanation");
}

#[test]
fn multi_percent_comment_markers_remain_intact() {
    let document = explore_document("%%heading\n  %%%details\nfact. %%inline");

    assert_eq!(
        document.render(),
        "%%heading\n% %%details\n\nfact. %%inline"
    );
}

#[test]
fn percent_bang_comment_marker_remains_intact() {
    let document = explore_document(
        "%! predicate(+Input) is det.\n%?- predicate(X).\n%@ true.\nfact. %@ result",
    );

    assert_eq!(
        document.render(),
        "%! predicate(+Input) is det.\n%?- predicate(X).\n%@ true.\n\nfact. %@ result"
    );
}

#[test]
fn primitive_comments_render_without_contextual_placement() {
    let document = explore_document("  %line\nfact. %inline");
    let comments: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Comment(comment) => match comment.as_ref() {
                Comment::Line(comment) => Some(comment.render()),
                Comment::Inline(comment) => Some(comment.render()),
                Comment::Vertical(_) | Comment::Block(_) => None,
            },
            _ => None,
        })
        .collect();

    assert_eq!(comments, ["  % line", "% inline"]);
}

#[test]
fn inline_comment_does_not_split_item() {
    let document = explore_document("person(X) :- human(X), % explanation\n active(X).");
    let items: Vec<_> = document
        .entries
        .iter()
        .filter(|entry| matches!(entry, Entry::Item(_)))
        .collect();

    assert_eq!(items.len(), 1);
}

#[test]
fn comments_are_ignored_during_item_discovery() {
    let document = explore_document(
        "% heading\n/* before */\n\nfact. % after\npredicate(X) :- % middle\n body(X).",
    );
    let items: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) if !matches!(item.as_ref(), Item::Whitespace(_)) => Some(item),
            _ => None,
        })
        .collect();

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].source(), "fact.");
    assert_eq!(items[0].span().start_line, 4);
    assert_eq!(items[1].source(), "predicate(X) :- % middle\n body(X).");
    assert_eq!(items[1].span().start_line, 5);
    assert_eq!(items[1].span().end_line, 6);
}

#[test]
fn discovers_whitespace_only_lines_as_void_space_items() {
    let document = explore_document("first.\n\n   \n\t\nsecond.");
    let void_spaces: Vec<_> = document
        .entries
        .iter()
        .filter_map(|entry| match entry {
            Entry::Item(item) => match item.as_ref() {
                Item::Whitespace(Whitespace::VoidSpace(space)) => Some(space),
                _ => None,
            },
            _ => None,
        })
        .collect();

    assert_eq!(void_spaces.len(), 3);
    assert_eq!(void_spaces[0].span.start_line, 2);
    assert_eq!(void_spaces[0].source, "\n");
    assert_eq!(void_spaces[1].source, "   \n");
    assert_eq!(void_spaces[2].source, "\t\n");
}

#[test]
fn groups_consecutive_void_space_items() {
    let document = explore_document("first.\n\n\nsecond.");
    let group = document.entries.iter().find_map(|entry| match entry {
        Entry::Group(Group::Continuous(group))
            if matches!(
                group.items[0].as_ref(),
                Item::Whitespace(Whitespace::VoidSpace(_))
            ) =>
        {
            Some(group)
        }
        _ => None,
    });

    assert_eq!(group.expect("continuous void-space group").items.len(), 2);
}

#[test]
fn one_void_space_remains_an_individual_item() {
    let document = explore_document("first.\n\nsecond.");

    assert!(document.entries.iter().all(|entry| !matches!(
        entry,
        Entry::Group(Group::Continuous(group))
            if matches!(
                group.items[0].as_ref(),
                Item::Whitespace(Whitespace::VoidSpace(_))
            )
    )));
}

#[test]
fn counts_nested_fact_arguments() {
    let document = explore_document("person(alice, address(city, street)).");
    let Entry::Item(item) = &document.entries[0] else {
        panic!("expected item")
    };
    let Item::Fact(fact) = item.as_ref() else {
        panic!("expected fact")
    };

    assert_eq!((fact.name, fact.arity), ("person", 2));
}

#[test]
fn discovers_macros_only_with_swi_option() {
    let source = "#define(value, out).\n#define(next(X), Out) :- succ(X, Out).";
    let regular = explore_document(source);
    let swi = explore_document_with_options(source, ExploreOptions { swi: true });

    assert!(regular.entries.iter().all(|entry| !matches!(
        entry,
        Entry::Item(item)
            if matches!(item.as_ref(), Item::Macro(_) | Item::Predicate(Predicate::Macro(_)))
    )));
    assert!(swi.entries.iter().any(
        |entry| matches!(entry, Entry::Item(item) if matches!(item.as_ref(), Item::Macro(_)))
    ));
    assert!(swi.entries.iter().any(|entry| matches!(
        entry,
        Entry::Item(item)
            if matches!(item.as_ref(), Item::Predicate(Predicate::Macro(_)))
    )));
}
