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
% |||
% When at least one item in group is multiline - no alignment on head/body separator 
% <<<
same(X) :- first(X),
           not_a_first(X).
same(XYZ) :- second(XYZ).
same(X,YYY) :- first(X,YYY).
same(X,Y) :- second(X,Y).
other(X) :- first(X).
other(X) :- second(X).
% >>>
same(X) :-
    first(X),
    not_a_first(X).

same(XYZ) :- second(XYZ).

same(X,YYY) :- first(X,YYY).
same(X,Y)   :- second(X,Y).


other(X) :- first(X).
other(X) :- second(X).
