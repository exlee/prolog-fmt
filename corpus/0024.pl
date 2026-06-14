% vim: ft=prolog
% making sure that vertical comments are aligned
% <<<
test(_) :-
    aaaaaaaaa, % inline 1
    bbb, % inline 2
    cccccc. % inline 3
% >>>
test(_) :-
    aaaaaaaaa, % inline 1
    bbb,       % inline 2
    cccccc.    % inline 3
