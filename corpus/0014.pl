% vim: ft=prolog
% Assignment operators and numeric values align across nearby lines.
% <<<
values :- A= 123,
B = 2,
C = 3,

% Hi there!

D = 4,
Evening = 5,
Four = 6.
% >>>
values :-
    A       = 123,
    B       =   2,
    C       =   3,

% Hi there!

    D       =   4,
    Evening =   5,
    Four    =   6.
