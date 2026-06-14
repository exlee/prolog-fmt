% vim: ft=prolog
% | in CHR rules should be at the start of next line, not at the end of first one
% 2 lines between heads (different atom)
% <<<
state(S) <=> \+ workable_state(S) | true.
state(S) ==> workable_state(S) | transition(S, visit_page).

transition(S, visit_page), is_page(P) ==> workable_state(S) |  transition(S, #{visit: P}).

transition(S, #{visit: P} ) ==>  workable_state(S), 
                            \+ memberchk(visit(_), S.history) |
                            next_state(S, visit(P)).
% >>>
state(S) <=>
    \+ workable_state(S)
    | true.

state(S) ==>
    workable_state(S)
    | transition(S, visit_page). 


transition(S, visit_page), is_page(P) ==>
    workable_state(S)
    | transition(S, #{visit: P}).

transition(S, #{visit: P} ) ==>
    workable_state(S),
    \+ memberchk(visit(_), S.history)
    | next_state(S, visit(P)).

