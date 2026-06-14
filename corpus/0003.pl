% vim: ft=prolog
% A newline after an arrow makes the conditional multiline.
% <<<
value(X) :- a(X) ->
 b(X) ; c(X).
% >>>
value(X) :-
    a(X)
    -> b(X)
    ;  c(X).
