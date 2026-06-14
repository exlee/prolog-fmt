# prolog-fmt

`prolog-fmt` is an early-stage, authoriative discovery-driven formatter for
Prolog source files. It first identifies source entities such as facts,
predicates, directives, comments, and whitespace, then renders those discovered
entities using type-specific formatting rules.

The formatter currently handles ordinary predicates, facts, initialization
calls and declarations, queries, DCGs, CHR rules, comments, bracket layout,
spacing, and several alignment rules. SWI-Prolog macro discovery is available
with `--swi` (though there are no specific rules for formatting).

## Pitch

- it is authorative and it will vomit letters on the screen if you forget a comma or a dot
  (making mistakes easier to spot)
  ```
        remove  │
        this dot│ % after (easy to stop an issue):
               ││
  first :-     ││ first :-
      one,     ││     one,
      two,     ││     two,
      three.◀──┘│     three second :- alpha,
                │
  second :-     │     beta.
      alpha,    │
      beta.     │
  ```
- it formats brackets[^brackets] depending on newline position
 (e.g. inserting newline after 2nd item will keep 2 items per row)

- it's fast; Rust, so there's almost non-existant startup, in fact:
  ```text
  $ wc -l samples/chr/chr_translate_bootstrap.pl
      2496 samples/chr/chr_translate_bootstrap.pl

  $ hyperfine "target/debug/prolog-fmt samples/chr/chr_translate_bootstrap.pl"
  Benchmark 1: target/debug/prolog-fmt samples/chr/chr_translate_bootstrap.pl
    Time (mean ± σ):      34.2 ms ±   0.7 ms    [User: 33.0 ms, System: 2.7 ms]
    Range (min … max):    32.7 ms …  35.8 ms    78 runs
  ```

[^brackets]: all kind of - square-brackets, braces, parentheses, angled etc.

## Authoritative Formatting

`prolog-fmt` takes an authoritative approach rather than an adjustive
approach. It does not begin with the existing layout and make a series of
small corrections. Instead, it begins with the formatter's definition of how
the code should look and renders the document into that form.

To do this, the source is discovered as structured entities. A document is
split into items such as predicates, facts, directives, comments, and
whitespace. Predicates are refined into their specific kinds and split into
clauses. Each discovered type owns the rules for rendering itself, while
higher-level entities coordinate contextual concerns such as grouping,
spacing, and alignment.

This architecture makes the formatter straightforward to extend: support for
a new construct or rule can be added to the entity that owns it without
teaching a sequence of text adjustments about every surrounding case. The
current rule set is still limited, but the discovery and rendering model is
already robust enough to format most ordinary Prolog files.

A small number of explicit rules do use authored layout as a formatting
signal, such as user-selected breaks inside brackets, conditionals, and
disjunctions. These are deliberate inputs to the authoritative render rather
than an attempt to preserve the original layout generally.


```
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┳━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃   AUTHORATIVE FORMATTING    ┃    ADJUSTIVE FORMATTING     ┃
┃ ━━━━━━━━━━━━━━━━━━━━━━━━━━━━╋━━━━━━━━━━━━━━━━━━━━━━━━━━━━ ┃
┃                             ┃                             ┃
┃ Source text                 ┃    Source text              ┃
┃     |                       ┃        |                    ┃
┃     v                       ┃        v                    ┃
┃ Predicate                   ┃    foo(X):-one(X),two(X).   ┃
┃ |-- Head: foo(X)            ┃        |                    ┃
┃ `-- Clauses: one(X), two(X) ┃        +-- add spaces       ┃
┃     |                       ┃        +-- add newline      ┃
┃     v                       ┃        +-- fix indentation  ┃
┃ foo(X) :-                   ┃        |                    ┃
┃     one(X),                 ┃        v                    ┃
┃     two(X).                 ┃    foo(X) :-                ┃
┃                             ┃        one(X),              ┃
┃                             ┃        two(X).              ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┻━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛
```

Currently extracted structures:

```text
source
└── document
    └── entries
        ├── item
        │   ├── fact
        │   ├── predicate
        │   │   ├── regular predicate
        │   │   │   └── clauses
        │   │   │       ├── ordinary clause
        │   │   │       ├── conditional clause
        │   │   │       ├── disjunction clause
        │   │   │       └── following operator
        │   │   │           ├── conjunction
        │   │   │           ├── disjunction
        │   │   │           └── vertical pipe
        │   │   ├── DCG predicate
        │   │   ├── CHR predicate
        │   │   │   ├── one-sided rule
        │   │   │   │   └── clauses
        │   │   │   ├── simplification rule
        │   │   │   │   └── clauses
        │   │   │   └── simpagation rule
        │   │   │       └── clauses
        │   │   └── macro predicate [SWI only: requires --swi]
        │   ├── query
        │   ├── initialization
        │   │   ├── call
        │   │   └── declaration
        │   │       └── declaration entries
        │   ├── macro item [SWI only: requires --swi]
        │   └── whitespace
        │       └── void space
        ├── group
        │   ├── continuous group
        │   │   └── references to items, in source order, at least two
        │   └── split group
        │       └── references to continuous groups, in source order, at least two
        └── comment
            ├── inline comment
            ├── line comment
            ├── vertical comment
            │   └── references to inline comments on consecutive lines
            └── block comment
                └── references to consecutive line comments
```



## Installation

Build or install the formatter with Cargo:

```sh
cargo build --release
cargo install --path .
```

## Usage

Format a file to standard output:

```sh
prolog-fmt source.pl
```

Format standard input:

```sh
prolog-fmt < source.pl
```

Rewrite a file:

```sh
prolog-fmt --write source.pl
```

Inspect discovered items, groups, comments, and references instead of
formatting:

```sh
prolog-fmt --debug source.pl
```

Enable SWI-Prolog extensions:

```sh
prolog-fmt --swi source.pl
```

Available options:

```text
-w, --write  Write result to FILE
-d, --debug  Show detected items
    --swi    Enable SWI-Prolog extensions
-h, --help   Print help
```

## Inspecting Changes

The repository includes a helper that formats files without modifying them and
compares the result using `difft`:

```sh
scripts/diff.rb examples/scenarios.pl
scripts/diff.rb samples/**/*.pl
```

Set `DIFF` to use another comparison command.

## Kakoune

The Kakoune integration lives in
`plugins/kakoune/prolog-format.kak`. It provides:

- `prolog-fmt` for formatting on demand through Kakoune's `:format` command.
- `prolog-fmt-save` for formatting Prolog buffers before writes.
- `prolog-fmt-save-hook` for enabling format-on-save in the current buffer.

The `prolog_fmt_cmd` option selects the formatter command and flags.

## Development

Run the Rust tests and corpus fixtures:

```sh
cargo test
rake corpus:all
```

Run one corpus fixture:

```sh
rake corpus:0029
```

Formatting decisions and architecture notes are recorded in `design/`.

## License

`prolog-fmt` is available under the MIT License. See `LICENSE`.
