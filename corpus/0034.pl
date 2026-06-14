% vim: ft=prolog
% SWI single-sided unification rules are predicates, not facts.
% <<<
address_domain(localhost:_Port, Domain) =>
    Domain = inet.

address_domain(Iface:_Port, Domain) =>
    catch(ip_name(IP, Iface), error(_,_), fail),
    Domain = inet6.
% >>>
address_domain(localhost: _Port, Domain) => Domain = inet.

address_domain(Iface:     _Port, Domain) =>
    catch(ip_name(IP, Iface), error(_,_), fail),
    Domain = inet6.
