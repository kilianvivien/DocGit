#!/usr/bin/env python3
"""A small model of import, positions, points and commits, checked with fixed cases and random ones.

It tests the rules in docs/ARCHITECTURE.md, not their final implementation.
Needs Python 3.9 and git. Run: python3 points_model.py
"""
import itertools, os, random, subprocess, tempfile

ABSENT = None  # a block that is not in a text


# ---- the rules ------------------------------------------------------------

def read_return(sent, returned, before):
    """A returned file only speaks for the passages its author touched.

    sent: the text of the version the file started from, exactly as it was exported.
    before: the positions this source already held.
    """
    touched = {b: returned.get(b) for b in {*sent, *returned} if returned.get(b) != sent.get(b)}
    unclear = {b for b, t in touched.items() if t and '[' in t}  # still holds brackets: a person must answer
    return {**before, **{b: t for b, t in touched.items() if b not in unclear}}, touched, unclear


def take_in(state, source, positions):
    """Bring one source's positions into a working branch. Never touches a decision."""
    new = {'base': state['base'], 'alts': {b: dict(a) for b, a in state['alts'].items()}, 'decisions': dict(state['decisions'])}
    for b in {*positions, *(b for b, a in new['alts'].items() if source in a)}:
        alts = new['alts'].setdefault(b, {})
        alts.pop(source, None)
        if b in positions and positions[b] != state['base'].get(b):
            alts[source] = positions[b]
        if not alts:
            del new['alts'][b]
    return new


def text(state):
    """The working text. Open points stand in brackets, with every alternative."""
    out = {}
    for b in {*state['base'], *state['alts'], *state['decisions']}:
        if b in state['decisions']:
            t = state['decisions'][b]['words']
        elif b in state['alts']:
            t = ' '.join(f'[{a or "-"}]' for a in dict.fromkeys([state['base'].get(b), *(state['alts'][b][s] for s in sorted(state['alts'][b]))]))
        else:
            t = state['base'].get(b)
        if t is not ABSENT:
            out[b] = t
    return out


def moved(state):
    """Decisions whose source now asks for something else."""
    return {b for b, d in state['decisions'].items() if d['from'] in state['alts'].get(b, {}) and state['alts'][b][d['from']] != d['words'] or d['from'] not in state['alts'].get(b, {}) and d['from'] != 'own'}


def decide(state, b, source, words=ABSENT):
    return {**state, 'decisions': {**state['decisions'], b: {'words': words if source == 'own' else state['alts'][b][source], 'from': source}}}


# ---- fixed cases ----------------------------------------------------------

BASE = {'pay': '30 days', 'proof': '10 days', 'answer': '15 days', 'keep': 'ten years'}


def session():
    s = {'base': BASE, 'alts': {}, 'decisions': {}}
    council = {'pay': '45 days', 'proof': '20 days'}
    s = take_in(take_in(s, 'council', council), 'assembly', {'pay': '60 days', 'proof': '5 days'})
    return decide(s, 'proof', 'council'), council


def case_agreement_survives():
    s, council = session()
    pos, _, _ = read_return(text(s), {**text(s), 'proof': '15 days'}, council)
    after = take_in(s, 'council', pos)
    assert after['decisions']['proof']['words'] == '20 days' and moved(after) == {'proof'}


def case_untouched_is_not_a_change():
    s, council = session()
    returned = {**text(s), 'answer': '30 days'}  # one edit in the circulated text
    pos, touched, _ = read_return(text(s), returned, council)
    assert touched == {'answer': '30 days'} and pos['pay'] == '45 days'
    old = {**BASE, **council}  # what a plain comparison with the party's previous file would report
    naive = {b for b in returned if returned[b] != old.get(b)}
    assert naive == {'answer', 'pay'}, naive  # the brackets would be read as a new demand from the Council
    return f'{len(naive)} changes with a plain comparison, {len(touched)} real'


def case_withdrawal_is_recorded():
    s, council = session()
    pos, touched, _ = read_return(text(s), {**text(s), 'pay': '30 days'}, council)
    after = take_in(s, 'council', pos)
    assert 'council' not in after['alts']['pay'] and after['alts']['pay'] == {'assembly': '60 days'} and 'pay' in touched


def case_brackets_edited():
    s, council = session()
    pos, _, unclear = read_return(text(s), {**text(s), 'pay': '[45 days] [50 days]'}, council)
    assert unclear == {'pay'} and pos['pay'] == '45 days'


def case_unmarked_edit():
    s, council = session()
    sent, rejected = text(s), {**text(s), 'answer': '30 days'}  # the file with its tracked changes rejected
    assert {b for b in sent if sent[b] != rejected[b]} == {'answer'}


def case_git_needs_one_base():
    """A file that starts from session 1, imported after session 2, gives Git two equally good ancestors."""
    with tempfile.TemporaryDirectory() as d:
        env = {**os.environ, **{f'GIT_{r}_{k}': v for r in ('AUTHOR', 'COMMITTER') for k, v in (('NAME', 'A'), ('EMAIL', 'a@example.org'), ('DATE', '2026-03-01T00:00:00Z'))}}
        git = lambda *a: subprocess.run(['git', '-C', d, *a], check=True, capture_output=True, text=True, env=env).stdout.split()
        git('init', '-q')
        tree = git('write-tree')[0]
        commit = lambda m, *p: git('commit-tree', tree, '-m', m, *itertools.chain(*(('-p', x) for x in p)))[0]
        proposal = commit('proposal')
        c1 = commit('council 1', proposal)
        s1 = commit('session 1', proposal, c1)
        c2 = commit('council 2', c1)
        s2 = commit('session 2', s1, c2)
        late = commit('council 3, started from session 1', c2, s1)
        assert set(git('merge-base', '--all', s2, late)) == {c2, s1}
        right = commit('council 3, started from session 2', c2, s2)
        assert git('merge-base', '--all', s2, right) == [s2]


# ---- random cases ---------------------------------------------------------

def random_checks(n=3000):
    rnd, sources = random.Random(4), 'abcdef'
    for _ in range(n):
        base = {f'b{i}': f't{i}' for i in range(8)}
        s = {'base': base, 'alts': {}, 'decisions': {}}
        pos = {k: {b: rnd.choice([ABSENT, 'x', 'y', 'z', base[b]]) for b in rnd.sample(sorted(base), 3)} for k in sources}
        ends = []
        for _ in range(4):  # any order gives the same result
            t = s
            for k in rnd.sample(sources, 6):
                t = take_in(t, k, pos[k])
            ends.append(t)
        assert all(e == ends[0] for e in ends)
        s = ends[0]
        for b in rnd.sample(sorted(s['alts']), min(3, len(s['alts']))):
            s = decide(s, b, rnd.choice(sorted(s['alts'][b])))
        assert read_return(text(s), text(s), pos['a'])[:2] == (pos['a'], {})  # an unchanged file changes nothing
        new = {**text(s), rnd.choice(sorted(base)): 'new'}
        p, touched, _ = read_return(text(s), new, pos['a'])
        after = take_in(s, 'a', p)
        assert after['decisions'] == s['decisions']  # no decision moves on its own
        assert take_in(after, 'a', p) == after  # twice is the same as once
        for b, a in s['alts'].items():  # nothing another source asked for is lost
            assert all(after['alts'].get(b, {}).get(k) == v and k in after['alts'].get(b, {}) for k, v in a.items() if k != 'a')
    return f'{n} random negotiations with 6 sources'


def random_bases(n=400):
    """Find the version a returned file started from by counting the blocks it shares with each export."""
    rnd, right, tied, wrong = random.Random(5), 0, 0, 0
    for _ in range(n):
        v = [{i: rnd.random() for i in range(200)}]
        for _ in range(7):  # eight exports, each a few edits apart
            v.append({**v[-1], **{rnd.randrange(200): rnd.random() for _ in range(rnd.randint(0, 6))}})
        true = rnd.randrange(8)
        back = {**v[true], **{rnd.randrange(200): rnd.random() for _ in range(rnd.randint(1, 40))}}
        score = [sum(back[i] == e[i] for i in back) for e in v]
        best = [i for i, x in enumerate(score) if x == max(score)]
        right += best == [true]
        tied += len(best) > 1 and true in best
        wrong += true not in best
    return f'{right} of {n} found alone, {tied} tied, {wrong} wrong'


for f in [v for k, v in sorted(globals().items()) if k.startswith(('case_', 'random_')) and callable(v)]:
    print(f'ok  {f.__name__:32} {f() or ""}')
