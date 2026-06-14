% vim: ft=prolog
% Nested multiline brackets format from inner to outer.
% <<<
value([outer({a,
b}), second,
third]).
% >>>
value([
        outer({
                a,
                b
        }), second,
        third
]).
