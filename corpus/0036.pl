% vim: ft=prolog
% Constraint assignment keeps #= together while aligning.
% <<<
houses :-
England #     = Red,
Spain #       = Dog,
Coffee #      = Green,
Ukraine #     = Tea,
Green #       = Ivory + 1.
% >>>
houses :-
    England #= Red,
    Spain   #= Dog,
    Coffee  #= Green,
    Ukraine #= Tea,
    Green   #= Ivory + 1.
