% vim: ft=prolog
% Indented block-comment markers move to line start and shift their content right.
% <<<
drawio :-
    load_file,
    %open("output.xml", write, Stream),
    %close(Stream),
    drawio_wrapper,
    halt.
% >>>
drawio :-
    load_file,
%   open("output.xml", write, Stream),
%   close(Stream),
    drawio_wrapper,
    halt.
