% vim: ft=prolog
% When same-head predicate groups are in <= 3 distance - align head/body separator
% (in this case ':-')
% <<<
same(X) :- first(X).
same(X) :- second(X).
same(X,Y) :- first(X,Y).
same(X,Y) :- second(X,Y).
other(X) :- first(X).
other(X) :- second(X).
% >>>
same(X)   :- first(X).
same(X)   :- second(X).

same(X,Y) :- first(X,Y).
same(X,Y) :- second(X,Y).


other(X) :- first(X).
other(X) :- second(X).
