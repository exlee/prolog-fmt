% vim: ft=prolog
% Special case for cascading condition
% <<<
predicate :-
(   rule(C,R) ->
    Ds = RDs,
    Rs = [R | RRs],
    OCs = ROCs
;   C = (handler _) ->
    format('CHR compiler WARNING: ~w.\n',[C]),
    format('    `-->  SICStus compatibility: ignoring handler/1 declaration.\n',[]),
    Ds = RDs,
    Rs = RRs,
    OCs = ROCs
;   C = (:- chr_option(OptionName,OptionValue)) ->
    handle_option(OptionName,OptionValue),
    Ds = RDs,
    Rs = RRs,
    OCs = ROCs
;   Ds = RDs,
    Rs = RRs,
    OCs = [C|ROCs]
),
partition_clauses(Cs,RDs,RRs,ROCs,Mod).
% >>>
predicate :-
    (  rule(C,R) ->
       Ds = RDs,
       Rs = [R | RRs],
       OCs = ROCs
    ;  C = (handler _) ->
       format('CHR compiler WARNING: ~w.\n',[C]),
       format('    `-->  SICStus compatibility: ignoring handler/1 declaration.\n',[]),
       Ds = RDs,
       Rs = RRs,
       OCs = ROCs
    ;  C = (:- chr_option(OptionName,OptionValue)) ->
       handle_option(OptionName,OptionValue),
       Ds = RDs,
       Rs = RRs,
       OCs = ROCs
    ;  Ds = RDs,
       Rs = RRs,
       OCs = [C|ROCs]
    ),
    partition_clauses(Cs,RDs,RRs,ROCs,Mod).
