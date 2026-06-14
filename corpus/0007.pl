% vim: ft=prolog
% Unbalanced predicates are tainted and left unchanged.
% <<<
broken(X) ==> guard(X) | body((X).
% >>>
broken(X) ==> guard(X) | body((X).
