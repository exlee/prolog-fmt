% vim: ft=prolog
% Multiline DCG bodies use regular clause indentation.
% <<<
format_menu_([N|Ms], M) -->
format_element(M),
"   ",
format_menu_(Ms, N).

format_menu_([], _) --> [].
% >>>
format_menu_([N|Ms], M) -->
    format_element(M),
    "   ",
    format_menu_(Ms, N).

format_menu_([], _) --> [].
