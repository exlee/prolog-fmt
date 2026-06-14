% vim: ft=prolog
% Multiline brackets apply in predicate heads and clauses.
% <<<
head(a,
b) :- body([one,
two]).
% >>>
head(
    a,
    b
) :-
    body([
        one,
        two
    ]).
% |||
% similar example to show nesting of brackets
% <<<
head(a,
b) :- body(
[one,
two]).
% >>>
head(
    a,
    b
) :-
    body(
        [
            one,
            two
        ]
    ).
