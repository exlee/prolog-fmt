% vim: ft=prolog
% missing dot case
% <<<
first :-
    one,
    two,
    three,
    second

:- alpha, beta.
% >>>
first :-
    one,
    two,
    three,
    second :- alpha,
    beta.
