% vim: ft=prolog
% Dictionary values align after their colons.
% <<<
value :- ST = #{
step: 0,
history: [],
current: none,
logged: false
}.
% >>>
value :-
    ST = #{
        step:    0,
        history: [],
        current: none,
        logged:  false
    }.
