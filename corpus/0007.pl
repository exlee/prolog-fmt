% vim: ft=prolog
% Unbalanced predicates are tainted and left unchanged.
% <<<
broken(X) ==> guard(X) | body((X).
% >>>
broken(X) ==> guard(X) | body((X).
% |||
% An unbalanced regular predicate is also left unchanged.
% <<<
broken(X) :- first(X), second((X).
% >>>
broken(X) :- first(X), second((X).
% |||
% Tainted predicates only limit to a specific item.
% An unbalanced regular predicate is also left unchanged.
% <<<
broken(X) :- first(X), second((X).

non_broken(_) :- a, b,
                 c, d, e.
% >>>
broken(X) :- first(X), second((X).

non_broken(_) :- a,
                 b,
                 c,
                 d,
                 e.
