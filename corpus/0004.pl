% vim: ft=prolog
% A disjunction broken before a semicolon becomes one aligned clause.
% <<<
test :- hello, one
; two ; three ; four, bob, likes, apples.
% >>>
test :-
    hello, one
           ; two
           ; three
           ; four,
           bob, likes, apples.
