% vim: ft=prolog
% Predicate groups use arity and group boundaries when composing spacing.
% <<<
same(X) :- first(X).
same(X) :- second(X).
same(X,Y) :- first(X,Y).
same(X,Y) :- second(X,Y).
other(X) :- first(X).
other(X) :- second(X).
% >>>
same(X) :- first(X).
same(X) :- second(X).

same(X,Y) :- first(X,Y).
same(X,Y) :- second(X,Y).


other(X) :- first(X).
other(X) :- second(X).
