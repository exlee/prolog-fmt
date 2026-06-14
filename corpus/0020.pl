% vim: ft=prolog
% Inline and line comments remain attached to their discovered context.
% <<<
value(X) :- first(X), % inline
  % line
 second(X).
% >>>
value(X) :-
    first(X), % inline
  % line
    second(X).
