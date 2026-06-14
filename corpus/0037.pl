% vim: ft=prolog
% Head comments on multiline bracket clauses remain on the head and render once.
% <<<
problem(1, P) :- % shokyuu
        P = [[1,_,_],
             [_,2,_]].


problem(2, P) :-  % shokyuu
        P = [[_,_,2],
             [_,4,_]].
% >>>
problem(1, P) :- % shokyuu
    P = [
        [1,_,_],
        [_,2,_]
    ].

problem(2, P) :- % shokyuu
    P = [
        [_,_,2],
        [_,4,_]
    ].
