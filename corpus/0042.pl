% vim: ft=prolog
% <<<
ttt :- a,
b
c.
% >>>
ttt :-
    a,
    b c.
% <<<
ttt :- a
b
c.
% >>>
ttt :- a b c.
% <<<
findall(abc
  def
  ghi).
% >>>
findall(abc def ghi).
% <<<
t :- format("one
two"
x).
% >>>
t :-
    format("one
two" x).
