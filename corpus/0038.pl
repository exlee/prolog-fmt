% vim: ft=prolog
% Multiline strings preserve all internal indentation and blank lines.
% <<<
drawio_wrapper :-
format("
<mxGraphModel grid=\"0\">
 <one-space />
  text  with  repeated  spaces
  <root>
    <mxCell id=\"0\" />
    ~@

    ~@
  </root>
</mxGraphModel>

", [drawio_all_elements, drawio_all_edges]).
% >>>
drawio_wrapper :-
    format("
<mxGraphModel grid=\"0\">
 <one-space />
  text  with  repeated  spaces
  <root>
    <mxCell id=\"0\" />
    ~@

    ~@
  </root>
</mxGraphModel>

", [drawio_all_elements, drawio_all_edges]).
