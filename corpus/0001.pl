% vim: ft=prolog
% Inline comments align vertically.
% <<<
parent(alice, bob) :-
    likes(alice, chocolate),
    likes(bob, chocolate),
    happy(bob). % Bob's always happy.
% >>>
parent(alice, bob) :-
    likes(alice, chocolate),
    likes(bob, chocolate),
    happy(bob).              % Bob's always happy.
