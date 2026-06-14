% vim: ft=prolog
% Nearby inline comments share an alignment window.
% <<<
my_predicate(X) :-
    X > 0, % this is X
    Y is X * 2,
    Z is Y + 3, % this is Z
    W is Z - 5,
    Result is W / 2, % this is result
    Result =:= 10.
% >>>
my_predicate(X) :-
    X > 0,           % this is X
    Y      is X * 2,
    Z      is Y + 3, % this is Z
    W      is Z - 5,
    Result is W / 2, % this is result
    Result =:= 10.
