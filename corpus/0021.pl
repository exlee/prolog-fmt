% vim: ft=prolog
% Missing "dot" case - formatting highlights the issue.
% since :- is not a clause separator, it's two parts are treated as one
% <<<
likes(Person, Food) :-
    likes_food(Person, Food),
    good_for_health(Food)
hates(Person, Thing) :-
    dislikes(Person, Thing),
    dangerous(Thing),
    not_allowed(Person, Thing).
% >>>
likes(Person, Food) :-
    likes_food(Person, Food),
    good_for_health(Food) hates(Person, Thing) :- dislikes(Person, Thing),
    dangerous(Thing),
    not_allowed(Person, Thing).
