"""Scores from a year-old snapshot against the commits after it.
measure.py GRAPHS HISTORY tune|final      (graphs from examples/graph.rs)"""
import sys, os, re, math, subprocess, collections, itertools
G, H, WHICH = sys.argv[1:4]
TUNE = 'nest trpc query helix ripgrep vector'.split()
HELD = 'excalidraw vite redux-toolkit trigger.dev rust-analyzer bat'.split()
CUT = '2025-12-27'
TEST = re.compile(r'(^|/)(tests?|__tests__|e2e|specs?|fixtures|mocks|__mocks__|playground|examples?|benches|benchmarks?|test_data|snapshots?|migrations?|templates?)(/|$)|\.(test|spec|bench|stories|d)\.[a-z]+$|(^|/)tests?\.rs$|_tests?\.rs$')
home = lambda p: p.rsplit('/', 1)[0] if '/' in p else '.'

def load(repo):
    F, D, U = {}, collections.Counter(), []
    size = {}
    for l in open(f'{G}/{repo}.tsv'):
        r = l.rstrip('\n').split('\t')
        if r[0] == 'F':
            if r[4] == '0' and not TEST.search(r[2]): F[int(r[1])] = (r[2], int(r[3]))
        elif r[0] == 'D':
            D[int(r[1])] += 1; size[int(r[1]), int(r[2])] = int(r[5])
        else: U.append(tuple(map(int, r[1:])))
    return F, D, [u for u in U if u[0] in F and u[1] in F], size

def commits(repo, span):
    out = subprocess.run(['git', '--no-optional-locks', '-C', f'{H}/{repo}', 'log', '--no-merges', '--no-renames', '--name-only', '--format=tformat:@@%an', *span, 'origin/HEAD'], capture_output=True, text=True, errors='replace').stdout
    found = []
    for l in out.split('\n'):
        if l.startswith('@@'): found.append([])
        elif l: found[-1].append(l)
    return found

def repo_data(repo):
    F, D, U, size = load(repo)
    at = {p: i for i, (p, _) in F.items()}
    keep = lambda cs: [s for s in ({at[p] for p in c if p in at} for c in cs) if 0 < len(s) <= 30]
    after = keep(commits(repo, [f'--since={CUT}T00:00:00Z']))
    before = keep(commits(repo, ['--since=2024-12-27T00:00:00Z', f'--until={CUT}T00:00:00Z']))
    mod = {i: home(p) for i, (p, _) in F.items()}
    return F, D, U, size, mod, after, before

def ranks(x):
    o = sorted(range(len(x)), key=x.__getitem__); r = [0.0] * len(x); i = 0
    while i < len(o):
        j = i
        while j + 1 < len(o) and x[o[j + 1]] == x[o[i]]: j += 1
        for k in range(i, j + 1): r[o[k]] = (i + j) / 2
        i = j + 1
    return r

def solve(A, b):
    n = len(b); M = [A[i][:] + [b[i]] for i in range(n)]
    for i in range(n):
        p = max(range(i, n), key=lambda k: abs(M[k][i])); M[i], M[p] = M[p], M[i]
        for k in range(n):
            if k != i and M[i][i]:
                f = M[k][i] / M[i][i]
                if f: M[k] = [a - f * b for a, b in zip(M[k], M[i])]
    return [M[i][n] / M[i][i] if M[i][i] else 0 for i in range(n)]

def residual(y, X):
    X = [[1.0] + list(r) for r in zip(*X)]; k = len(X[0])
    A = [[sum(r[i] * r[j] for r in X) + (1e-9 if i == j else 0) for j in range(k)] for i in range(k)]
    w = solve(A, [sum(r[i] * v for r, v in zip(X, y)) for i in range(k)])
    return [v - sum(a * b for a, b in zip(w, r)) for r, v in zip(X, y)]

def corr(a, b):
    ma, mb = sum(a) / len(a), sum(b) / len(b)
    s = math.sqrt(sum((x - ma) ** 2 for x in a) * sum((y - mb) ** 2 for y in b))
    return sum((x - ma) * (y - mb) for x, y in zip(a, b)) / s if s > 1e-9 else 0.0

def partial(x, y, controls):
    c = [ranks(v) for v in controls]
    return corr(residual(ranks(x), c), residual(ranks(y), c))

EXPECT = dict(internal=1, hidden=1, interface=-1, depth=1, reach=-1, neighbours=-1, context=-1)

def modules(data):
    F, D, U, size, mod, after, before = data
    inside = collections.defaultdict(list)
    for i in F: inside[mod[i]].append(i)
    linked, used_out, outer, near, wants, back = set(), set(), collections.defaultdict(set), collections.defaultdict(set), collections.defaultdict(set), collections.defaultdict(set)
    for a, b, n, _ in U:
        back[b].add(a)
        if mod[a] != mod[b]:
            linked |= {a, b}; used_out.add(b); outer[mod[b]].add((b, n)); wants[mod[a]].add((b, n))
            near[mod[a]].add(mod[b]); near[mod[b]].add(mod[a])
    touched, alone, prior = collections.Counter(), collections.Counter(), collections.Counter()
    for c in after:
        ms = {mod[i] for i in c}
        for m in ms: touched[m] += 1; alone[m] += len(ms) == 1
    for c in before:
        for m in {mod[i] for i in c}: prior[m] += 1
    rows = []
    for m, files in inside.items():
        if touched[m] < 5: continue
        lines = max(1, sum(F[i][1] for i in files)); defs = max(1, sum(D[i] for i in files))
        seen, todo = set(files), list(files)
        while todo:
            for a in back[todo.pop()]:
                if a not in seen: seen.add(a); todo.append(a)
        rows.append(dict(m=m, y=alone[m] / touched[m], lines=math.log(lines), files=math.log(len(files)), commits=math.log1p(prior[m]),
            internal=sum(F[i][1] for i in files if i not in linked) / lines, hidden=sum(F[i][1] for i in files if i not in used_out) / lines,
            interface=len(outer[m]) / defs, depth=lines / (1 + len(outer[m])), reach=(len(seen) - len(files)) / len(F),
            neighbours=len(near[m]), context=sum(size.get(d, 0) for d in wants[m]) / lines))
    return rows

def pairs(data):
    F, D, U, size, mod, after, before = data
    lines, prior, now = collections.Counter(), collections.Counter(), collections.Counter()
    for i in F: lines[mod[i]] += F[i][1]
    def together(cs, count):
        t = collections.Counter()
        for c in cs:
            ms = sorted({mod[i] for i in c})
            for m in ms: count[m] += 1
            if len(c) >= 2: t.update(itertools.combinations(ms, 2))
        return t
    later, earlier = together(after, now), together(before, prior)
    direct, needs = collections.Counter(), collections.defaultdict(set)
    for a, b, n, k in U:
        if mod[a] != mod[b]:
            direct[tuple(sorted((mod[a], mod[b])))] += 1; needs[mod[a]].add((b, n))
    live = sorted(m for m in now if now[m] >= 5)
    rows = []
    for a, b in itertools.combinations(live, 2):
        pa, pb = a.split('/'), b.split('/'); same = len(os.path.commonprefix([pa, pb]))
        shared = len(needs[a] & needs[b]) / math.sqrt((1 + len(needs[a])) * (1 + len(needs[b])))
        rows.append((later[a, b] >= 2, [math.log(lines[a] + 1) + math.log(lines[b] + 1), math.log1p(prior[a]) + math.log1p(prior[b]), same / max(len(pa), len(pb)), same / min(len(pa), len(pb)), len(pa) + len(pb) - 2 * same],
            [math.log1p(direct[a, b]), float(direct[a, b] > 0), shared], [math.log1p(earlier[a, b])]))
    return rows

def auc(score, y):
    r = ranks(score); p = sum(y); n = len(y) - p
    return (sum(a for a, t in zip(r, y) if t) - p * (p - 1) / 2) / (p * n) if p and n else float('nan')

def logistic(sets):
    """Each repository weighs the same."""
    k = len(sets[0][0][0]) + 1; w = [0.0] * k
    for _ in range(12):
        A = [[1e-3 * (i == j) for j in range(k)] for i in range(k)]; g = [-1e-3 * v for v in w]
        for X, y in sets:
            u = 1 / len(y)
            for r, t in zip(X, y):
                r = [1.0] + r; z = max(-30, min(30, sum(a * b for a, b in zip(w, r)))); p = 1 / (1 + math.exp(-z)); q = u * p * (1 - p)
                for i in range(k):
                    g[i] += u * (t - p) * r[i]; ri = q * r[i]
                    for j in range(k): A[i][j] += ri * r[j]
        w = [a + b for a, b in zip(w, solve(A, g))]
    return w

def standard(X):
    cs = list(zip(*X)); ms = [sum(c) / len(c) for c in cs]; ds = [math.sqrt(sum((v - m) ** 2 for v in c) / len(c)) or 1 for c, m in zip(cs, ms)]
    return [[(v - m) / d for v, m, d in zip(r, ms, ds)] for r in X]

if __name__ == '__main__':
    data = {r: repo_data(r) for r in TUNE + (HELD if WHICH == 'final' else [])}
    show = HELD if WHICH == 'final' else TUNE
    print('A. partial Spearman with staying inside'); print(f"{'':15}{'n':>4}{'local':>6}" + ''.join(f'{k:>11}' for k in EXPECT))
    sums = collections.defaultdict(list)
    for r in show:
        R = modules(data[r]); y = [q['y'] for q in R]
        if len(R) < 8: print(f'{r:15}{len(R):4} too few'); continue
        v = {k: partial([q[k] for q in R], y, [[q[c] for q in R] for c in ('lines', 'files', 'commits')]) for k in EXPECT}
        for k in v: sums[k].append(v[k])
        print(f'{r:15}{len(R):4}{sum(y)/len(y):6.2f}' + ''.join(f'{v[k]:11.2f}' for k in EXPECT))
    print(f"{'mean':25}" + ''.join(f'{sum(sums[k])/len(sums[k]):11.2f}' for k in EXPECT))
    print(f"{'right way':25}" + ''.join(f"{sum(x*EXPECT[k]>0 for x in sums[k]):>9}/{len(sums[k])}" for k in EXPECT))
    P = {r: pairs(data[r]) for r in data}
    VIEWS = {'base': lambda q: q[1], 'base+links': lambda q: q[1] + q[2], 'links only': lambda q: q[2], 'base+history': lambda q: q[1] + q[3], 'all': lambda q: q[1] + q[2] + q[3]}
    print('\nB. AUC, pairs of modules that change together'); print(f"{'':15}{'pairs':>7}{'yes':>6}" + ''.join(f'{k:>14}' for k in VIEWS))
    table = {}
    for name, view in VIEWS.items():
        w = logistic([(standard([view(q) for q in P[r]]), [q[0] for q in P[r]]) for r in TUNE if sum(q[0] for q in P[r])])
        print('  weights', name, [round(x, 2) for x in w])
        for r in show: table[r, name] = auc([sum(a * b for a, b in zip(w[1:], x)) for x in standard([view(q) for q in P[r]])], [q[0] for q in P[r]])
    for r in show: print(f'{r:15}{len(P[r]):7}{sum(q[0] for q in P[r]):6}' + ''.join(f'{table[r, k]:14.3f}' for k in VIEWS))
    print(f"{'mean':28}" + ''.join(f'{sum(table[r, k] for r in show)/len(show):14.3f}' for k in VIEWS))
