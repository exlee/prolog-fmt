% vim: ft=prolog
% Single-clause CHR rules stay on one line.
% <<<
state(S) <=> true.

visit(P) ==> transition(P).

keep(X) \ remove(X) <=> updated(X).
% >>>
state(S) <=> true.

visit(P) ==> transition(P).

keep(X) \ remove(X) <=> updated(X).
