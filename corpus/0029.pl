% vim: ft=prolog
% <<<
queen_value_truth(Q, N, 1) :- format("~w ~w q~n", [Q,N]).

queen_value_truth(Q, N, 0) :- format("~w ~w i~n", [Q,N]).
queen_value_truth(Q, N, _) :- format("~w ~w c~n", [Q,N]), false.
% >>>
queen_value_truth(Q, N, 1) :- format("~w ~w q~n", [Q,N]).
queen_value_truth(Q, N, 0) :- format("~w ~w i~n", [Q,N]).

queen_value_truth(Q, N, _) :-
    format("~w ~w c~n", [Q,N]),
    false.
