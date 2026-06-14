% vim: ft=prolog
% Inline and line comments remain attached to their discovered context.
% <<<
value(X) :- first(X), % inline
  % line
 second(X).
% >>>
value(X) :-
    first(X),  % inline
    % line
    second(X).
% |||
% Explanation:
% "inline" comment should be at column "max predicate width + 2"
% "line" comment should be aligned with previous indent column
