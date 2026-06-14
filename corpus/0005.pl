% vim: ft=prolog
% A disjunction broken after its first semicolon stays beside the head.
% <<<
test2 :- a ;
         b ; c ; d ; e, f, g.
% >>>
test2 :- a
         ; b
         ; c
         ; d
         ; e, f, g.
