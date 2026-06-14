% vim: ft=prolog
% Predicate separators inside a predicate head do not hide its signature.
% <<<
normal_form(A ==> B, NF) :- normal_form(not(A) \/ B, NF).
% >>>
normal_form(A ==> B, NF) :- normal_form(not(A) \/ B, NF).
% <<<
state(S0, S), [S] --> [S0].
% >>>
state(S0, S), [S] --> [S0].
% <<<
state(S0, S), [S] --> [S0].

other(S0, S), [S] --> [S0].
% >>>
state(S0, S), [S] --> [S0].

other(S0, S), [S] --> [S0].
