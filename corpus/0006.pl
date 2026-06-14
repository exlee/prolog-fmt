% vim: ft=prolog
% CHR rules split on their regular operators and the vertical pipe.
% <<<
kept(X) ==> guard(X) | first(X), second(X).
remove(X) <=> body(X).
keep(X) \ remove(X) <=> guard(X) | body(X).
% >>>
kept(X) ==>
    guard(X) |
    first(X),
    second(X).

remove(X) <=>
    body(X).

keep(X) \ remove(X) <=>
    guard(X) |
    body(X).
