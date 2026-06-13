%% vim: ft=prolog
:- use_module(library(debug)).
:- use_module(library(chr)).
:- use_module(library(record)).
:- use_module(library(macros)).

:- initialization(main, main).
:- chr_constraint state/1, transition/2, is_page/1, insert_pages/0.
   
#define(next(V), Out) :- succ(V,Out).
#define(append(L,N), Out) :- concat(L, [N], Out).

% ═══════════════════════════════════════════════════════════════
% Helpers — declarative classifications used by after/2 rules
% ═══════════════════════════════════════════════════════════════

% Pages visible to anonymous (no login required)
anon_page(landing).             % /
anon_page(listings).            % /listings
anon_page(listing_detail).      % /listing/{id}
anon_page(add_listing_page).    % /listing/insert (GET form)
anon_page(terms).               % /toc
anon_page(privacy).             % /privacy
anon_page(about_cv).            % /about-cv
anon_page(login_page).          % /login
anon_page(create_account_page). % /login/create

% Pages that require authentication
auth_page(home).                   % / (authenticated — home dashboard)
auth_page(resumes).                % /resume
auth_page(upload_resume_page).     % /resume/upload (GET)
auth_page(diy_resume_page).        % /resume/diy (GET)
auth_page(settings_close_account). % /settings/close-account
auth_page(requirements_page).      % /requirements (GET)
auth_page(feedback_page).          % /feedback (GET)

page(P) :- anon_page(P).
page(P) :- auth_page(P).


%portray(s(S,L,V,H)) :- 
  %format("Step: ~d Logged: ~q View: ~q History: ~q", [S,L,V,H]).

workable_state(S) :- S.step =< 5, \+ S.get(terminal, false).

insert_pages <=> findall(P, page(P), Pages), maplist(is_page, Pages).

state(S) <=> \+ workable_state(S) | true.
state(S) ==> workable_state(S) | transition(S, visit_page). 
             

next_state(S, Action) :-
    NextStep is S.step + 1,
    append(S.history, [Action], NewHistory),
                            NS = S.put_dict( #{step: NextStep, current: Action, history: NewHistory} ), state(NS).
    
    
                              
transition(S, visit_page), is_page(P) ==> workable_state(S) |  transition(S, #{visit: P}).
transition(S, #{visit: P} ) ==>  workable_state(S), 
                            \+ memberchk(visit(_), S.history) |
                            next_state(S, visit(P)).
                            
main(_) :- ST = #{
           step: 0,
           history: [], current: none, logged: false}, state(ST), insert_pages,
           chr_show_store(user). 
           
           
test :- true
        -> true ;  false.
           
test2 :- a ;
         b ; c ; d ; e, f, g.
