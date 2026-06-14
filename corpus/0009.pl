% vim: ft=prolog
% Free-standing multiline predicates have two blank lines around groups.
% <<<
before(X) :- first(X), second(X).
grouped(X) :- first(X).
grouped(X) :- second(X).
after(X) :- first(X), second(X).
% >>>
before(X) :-
    first(X),
    second(X).


grouped(X) :- first(X).
grouped(X) :- second(X).


after(X) :-
    first(X),
    second(X).
