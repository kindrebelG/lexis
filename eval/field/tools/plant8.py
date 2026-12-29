"""Plant known faults in copies of real repositories and see whether lexis names them.

Sites are chosen with this file's own reading of imports, never with lexis.
Usage: plant.py LEXIS REPOS_DIR OUT.tsv [repo ...]
"""
import collections, json, os, random, re, shutil, subprocess, sys, tempfile

EXT = {'.java': 'java', '.cs': 'cs', '.go': 'go', '.py': 'py', '.rb': 'rb', '.ts': 'ts', '.tsx': 'ts', '.rs': 'rs', '.php': 'php'}
SKIP = re.compile(r'(^|/)(tests?|specs?|__tests__|migrations?|node_modules|vendor|dist|build|examples?|docs?|e2e|mocks?|fixtures?|sandbox|generated|locale)(/|$)|[._-](test|spec|stories)\.|_test\.|Tests?\.(cs|java)$|\.d\.ts$|\.min\.|\.pb\.go|_gen\.go|\.g\.cs|\.Designer\.', re.I)
DECL = {
    'java': r'^public (?:final |abstract |sealed )*(?:class|interface|enum|record) (\w+)',
    'cs': r'^ *(?:public|internal) (?:sealed |abstract |static |partial )*(?:class|interface|enum|record) (\w+)',
    'go': r'^(?:type|func) ([A-Z]\w+)', 'py': r'^(?:class|def) (\w+)', 'rb': r'^ *class (\w+)',
    'ts': r'^export (?:default )?(?:async )?(?:abstract )?(?:class|interface|type|function|const|enum) (\w+)',
    'rs': r'^pub (?:struct|enum|trait|fn|async fn) (\w+)', 'php': r'^(?:final |abstract )*(?:class|interface|trait|enum) (\w+)'}
IMPORT = {'java': r'^import ', 'cs': r'^using ', 'go': r'^(?:import )?\s*(?:\w+ )?"', 'py': r'^from .* import ', 'rb': r'^require', 'ts': r'^import .* from ', 'rs': r'^(?:pub )?use ', 'php': r'^use '}
STORE = {
    'java': ('import java.sql.Connection;\nimport java.sql.DriverManager;\nimport org.postgresql.Driver;\n', '\nclass {N}DatabaseExport {{\n    void saveToDatabase(String sql) throws Exception {{\n        Connection databaseConnection = DriverManager.getConnection("jdbc:postgresql://db/app");\n        databaseConnection.createStatement().execute(sql);\n        databaseConnection.commit();\n    }}\n    void deleteFromDatabase(String sqlTable) {{ }}\n}}\n'),
    'cs': ('using Npgsql;\nusing System.Data.SqlClient;\n', '\npublic class {N}DatabaseExport {{\n    public void SaveToDatabase(string sql) {{\n        var databaseConnection = new SqlConnection("Server=db");\n        var sqlCommand = databaseConnection.CreateCommand();\n        sqlCommand.CommandText = sql;\n    }}\n    public void DeleteFromDatabase(string sqlTable) {{ }}\n}}\n'),
    'go': ('', '\nfunc save{N}ToDatabase(sql string) error {{\n\tdatabaseConnection, err := sqlx.Open("postgres", "postgres://db/app")\n\tif err != nil {{ return err }}\n\t_, err = databaseConnection.Exec(sql)\n\treturn err\n}}\n\nfunc delete{N}FromDatabase(sqlTable string) error {{ return nil }}\n'),
    'py': ('import psycopg2\nimport redis\n', '\n\ndef save_{n}_to_database(sql):\n    database_connection = psycopg2.connect("postgresql://db/app")\n    database_connection.cursor().execute(sql)\n    database_connection.commit()\n\n\ndef delete_{n}_from_database(sql_table):\n    redis_client = redis.Redis()\n    redis_client.delete(sql_table)\n'),
    'rb': ("require 'pg'\nrequire 'redis'\n", "\nclass {N}DatabaseExport\n  def save_to_database(sql)\n    database_connection = PG.connect(dbname: 'app')\n    database_connection.exec(sql)\n  end\n\n  def delete_from_database(sql_table)\n    redis_client = Redis.new\n    redis_client.del(sql_table)\n  end\nend\n"),
    'ts': ("import {{ Client as PostgresClient }} from 'pg';\nimport Redis from 'ioredis';\n", "\nexport async function save{N}ToDatabase(sql: string) {{\n  const databaseConnection = new PostgresClient('postgres://db/app');\n  await databaseConnection.query(sql);\n}}\n\nexport async function delete{N}FromDatabase(sqlTable: string) {{\n  const redisClient = new Redis();\n  await redisClient.del(sqlTable);\n}}\n"),
    'rs': ('use sqlx::postgres::PgPool;\nuse redis::Client;\n', '\npub async fn save_{n}_to_database(sql: &str) {{\n    let database_pool = PgPool::connect("postgres://db/app").await.unwrap();\n    sqlx::query(sql).execute(&database_pool).await.unwrap();\n}}\n\npub async fn delete_{n}_from_database(sql_table: &str) {{\n    let redis_client = Client::open("redis://db").unwrap();\n}}\n'),
    'php': ('', '\nfinal class {N}DatabaseExport\n{{\n    public function saveToDatabase(string $sql): void\n    {{\n        $databaseConnection = new \\PDO("pgsql:host=db");\n        $databaseConnection->exec($sql);\n    }}\n\n    public function deleteFromDatabase(string $sqlTable): void\n    {{\n        $redisClient = new \\Redis();\n    }}\n}}\n')}
COMMENT = {'py': '# ', 'rb': '# '}

def read(p): return open(p, encoding="utf-8-sig", errors="replace", newline="").read()
def camel(w): return ''.join(x[:1].upper() + x[1:] for x in re.split(r'[^A-Za-z0-9]', w))

class Repo:
    def __init__(self, root):
        self.root = root
        self.files = {}
        for d, ds, fs in os.walk(root):
            ds[:] = sorted(x for x in ds if x != '.git')
            for f in sorted(fs):
                rel = os.path.relpath(os.path.join(d, f), root)
                lang = EXT.get(os.path.splitext(f)[1])
                if lang and not SKIP.search(rel) and os.path.getsize(os.path.join(d, f)) < 200000:
                    self.files[rel] = (lang, read(os.path.join(d, f)))
        homes = collections.defaultdict(set)
        for f, (l, t) in self.files.items():
            for n in re.findall(DECL[l], t, re.M): homes[(l, n)].add(f)
        self.home = {k: next(iter(v)) for k, v in homes.items() if len(v) == 1 and len(re.findall(r'[A-Z][a-z]+|[a-z]+', k[1])) > 1 and len(k[1]) > 7}
        self.uses = collections.defaultdict(set)      # (user, used) -> names
        for f, (l, t) in self.files.items():
            for w in set(re.findall(r'\w+', re.sub(r'(//|#).*', '', t))):
                h = self.home.get((l, w))
                if h and h != f: self.uses[(f, h)].add(w)
        self.pairs = collections.defaultdict(list)
        for (a, b) in self.uses:
            x, y = a.split('/')[:-1], b.split('/')[:-1]
            i = 0
            while i < min(len(x), len(y)) and x[i] == y[i]: i += 1
            if i < len(x) and i < len(y): self.pairs[('/'.join(x[:i+1]), '/'.join(y[:i+1]))].append((a, b))

    def bring(self, name, lang, into, home):
        """The line another file brings `name` in with, fitted to `into`."""
        for f, (l, t) in self.files.items():
            if l != lang or f == home: continue
            for line in t.split('\n'):
                if re.match(IMPORT[lang], line) and re.search(r'\b%s\b' % name, line):
                    # `super::` means another place in another file: that would plant code that names nothing.
                    if lang == 'rs' and re.search(r'\b(super|self|crate)::', line): continue
                    if lang == 'ts':
                        if re.search(r"from '\.|from \"\.", line):
                            rel = os.path.relpath(os.path.splitext(home)[0], os.path.dirname(into))
                            return "import { %s } from '%s';" % (name, rel if rel.startswith('.') else './' + rel)
                        return "import { %s } from %s" % (name, line.split(' from ')[-1])
                    if lang == 'py':
                        m = re.match(r'from (\S+) import', line)
                        mod = m[1] if not m[1].startswith('.') else os.path.splitext(home)[0].replace('src/', '').replace('/', '.')
                        return f'from {mod} import {name}'
                    if lang == 'rs' and '{' in line: return re.sub(r'\{.*', name + ';', line)
                    return line.rstrip('\r')
        t = self.files[home][1]
        if lang == 'cs':
            m = re.search(r'^namespace ([\w.]+)', t, re.M); return m and f'using {m[1]};'
        if lang == 'go':
            return ''
        if lang == 'rb': return ''
        return None

USE = {'java': 'class {U} {{ private {T} given; {T} take() {{ return given; }} }}', 'cs': 'internal class {U} {{ private {T} _given; public {T} Take() {{ return _given; }} }}',
       'go': 'var _ {P}.{T}', 'py': 'def {u}(given):\n    return {T}', 'rb': 'def {u}\n  {T}\nend', 'ts': 'export const {u} = (given: typeof {T}) => given ?? {T};',
       'rs': 'fn {u}() {{ let _ = std::any::type_name::<{T}>(); }}', 'php': 'final class {U} {{ public function take(): ?{T} {{ return null; }} }}'}

def insert_use(repo, edits, into, home, rng):
    lang = repo.files[into][0]
    names = sorted(n for (l, n), h in repo.home.items() if h == home and l == lang)
    rng.shuffle(names)
    for name in names:
        line = repo.bring(name, lang, into, home)
        if line is None: continue
        text = edits.get(into, repo.files[into][1])
        lines = text.split('\n')
        at = [i for i, x in enumerate(lines) if re.match(IMPORT[lang], x)]
        if lang == 'go':
            m = re.search(r'^package (\w+)', repo.files[home][1], re.M)
            full = [x for f, (l, t) in repo.files.items() if l == 'go' for x in re.findall(r'"([^"\n]+)"', t) if x.endswith(os.path.dirname(home))]
            if not m or not full: continue
            i = next((i for i, x in enumerate(lines) if x.startswith('import (')), None)
            if i is None: continue
            lines.insert(i + 1, f'\t"{full[0]}"')
        elif line:
            if lang == 'php' and not at:
                at = [i for i, x in enumerate(lines) if x.startswith('namespace')]
            if lang in ('java', 'cs') and not at:
                at = [i for i, x in enumerate(lines) if x.startswith('package')]
            lines.insert((at[-1] + 1) if at else 0, line)
        u = 'keep' + camel(name)
        use = USE[lang].format(T=name, U=camel(u), u=u if lang == 'ts' else re.sub(r'(?<!^)(?=[A-Z])', '_', u).lower(), P=(re.search(r'^package (\w+)', repo.files[home][1], re.M) or [0, ''])[1] if lang == 'go' else '')
        edits[into] = '\n'.join(lines).rstrip('\n') + '\n\n' + use + '\n'
        return name
    return None

def business_dirs(repo):
    dirs = collections.defaultdict(list)
    for f, (l, t) in repo.files.items(): dirs[os.path.dirname(f)].append(f)
    machine = re.compile(r'sql|redis|database|postgres|mongo|storage|persist|repositor|infra|db|adapter|dao|orm|query|schema|record', re.I)
    return {d: fs for d, fs in dirs.items() if len(fs) >= 5 and not machine.search(d) and not any(re.search(r'\b\w*(sql|database|redis|postgres|mongo)\w*\b', repo.files[f][1], re.I) for f in fs)}

def plant(repo, kind, rng):
    """-> (edits, new files, where it must be named) or None"""
    edits = {}
    if kind == 'reversed':
        ok = sorted(p for p, l in repo.pairs.items() if len(l) >= 8 and (p[1], p[0]) not in repo.pairs)
        rng.shuffle(ok)
        for a, b in ok:
            for user, used in rng.sample(sorted(repo.pairs[(a, b)]), min(12, len(repo.pairs[(a, b)]))):
                if insert_use(repo, edits, used, user, rng): return edits, {}, [b, used]
        return None
    if kind == 'tangle':
        ok = sorted(p for p, l in repo.pairs.items() if 6 <= len(l) <= 40 and (p[1], p[0]) not in repo.pairs)
        rng.shuffle(ok)
        for a, b in ok:
            users = sorted({u for u, _ in repo.pairs[(a, b)]}); used = sorted({d for _, d in repo.pairs[(a, b)]})
            if len(users) < 4 or not used: continue
            edits, n = {}, 0
            for i in range(6):
                n += bool(insert_use(repo, edits, used[i % len(used)], users[i % len(users)], rng))
            if n >= 5 and len({(used[i % len(used)], users[i % len(users)]) for i in range(6)}) >= 5: return edits, {}, [a, b]
        return None
    if kind == 'leak':
        dirs = business_dirs(repo); ds = sorted(dirs); rng.shuffle(ds)
        for d in ds:
            # A place for machines, a list of re-exports or generated code is no business file.
            ok = [f for f in sorted(dirs[d]) if not re.search(r'stor(e|age)|repositor|client|gateway|adapter|\.gen\.|__init__|/doc\.', f, re.I) and re.search(DECL[repo.files[f][0]], repo.files[f][1], re.M)]
            if not ok: continue
            f = rng.choice(ok); lang, t = repo.files[f]
            head, body = STORE[lang]; stem = camel(os.path.splitext(os.path.basename(f))[0])
            head, body = head.format(), body.format(N=stem, n=re.sub(r'(?<!^)(?=[A-Z])', '_', stem).lower())
            lines = t.split('\n')
            if lang == 'go':
                i = next((i for i, x in enumerate(lines) if x.startswith('import (')), None)
                p = next(i for i, x in enumerate(lines) if x.startswith('package'))
                lines[(i if i is not None else p)+1:(i if i is not None else p)+1] = ['\t"github.com/jmoiron/sqlx"', '\t_ "github.com/lib/pq"'] if i is not None else ['', 'import (', '\t"github.com/jmoiron/sqlx"', '\t_ "github.com/lib/pq"', ')']
            elif head:
                at = [i for i, x in enumerate(lines) if re.match(IMPORT[lang], x)] or [i for i, x in enumerate(lines) if x.startswith('package')]
                lines[(at[0] if re.match(IMPORT[lang], lines[at[0]]) else at[0]+1) if at else 0:0] = head.rstrip('\n').split('\n') if at else head.rstrip('\n').split('\n')
            return {f: '\n'.join(lines).rstrip('\n') + '\n' + body}, {}, [f]
        return None
    if kind == 'copied-type':
        ok = []
        for (l, n), h in repo.home.items():
            t = repo.files[h][1]; m = re.search(r'(class|interface|struct|record|type)\s+%s\b' % n, t)
            if m and l != 'rb' and len(set(re.findall(r'\w{4,}', t[m.end():m.end()+1500]))) >= 20 and 20 < t.count('\n') < 250: ok.append((l, n, h))
        ok.sort()
        dirs = sorted({os.path.dirname(f) for f in repo.files})
        for l, n, h in rng.sample(ok, min(20, len(ok))):
            other = [d for d in dirs if d != os.path.dirname(h) and any(repo.files[f][0] == l and os.path.dirname(f) == d for f in repo.files)]
            if not other: continue
            d = rng.choice(other); new = f'{d}/{os.path.basename(h)}'
            if new in repo.files: continue
            t = repo.files[h][1]
            words = [w for w, c in collections.Counter(re.findall(r'\b[a-z]\w{5,}\b', t)).items() if c >= 2]
            if words: w = rng.choice(sorted(words)); t = re.sub(r'\b%s\b' % w, w + 'Changed', t)
            return {}, {new: t}, [n]
        return None
    if kind == 'copied-directory':
        dirs = collections.defaultdict(list)
        for f in repo.files: dirs[os.path.dirname(f)].append(f)
        ok = sorted(d for d, fs in dirs.items() if d and 5 <= len(fs) <= 40 and sum(bool(re.search(DECL[repo.files[f][0]], repo.files[f][1], re.M)) and len(set(re.findall(r'\w+', repo.files[f][1]))) > 25 for f in fs) >= 5)
        if not ok: return None
        d = rng.choice(ok); new = f'{d}_v2'
        return {}, {f'{new}/{os.path.basename(f)}': repo.files[f][1] for f in dirs[d]}, [new]
    if kind == 'harmless':
        for f, (l, t) in repo.files.items():
            c = COMMENT.get(l, '// ')
            if l == 'php': t2 = t + f'\n{c}reviewed: nothing to see in the database of orders\n'
            else: t2 = t.rstrip('\n') + f'\n\n{c}reviewed: nothing to see in the database of orders\n'
            edits[f] = t2.replace('\r\n', '\n').replace('\n', '\r\n') if l not in ('py', 'rb') else t2
        return edits, {}, []

EXPECT = {'reversed': {'against-the-grain', 'entangled', 'hub'}, 'tangle': {'entangled', 'hub', 'against-the-grain'}, 'leak': {'leak', 'many-concerns'}, 'copied-type': {'written-twice'}, 'copied-directory': {'copied-directory', 'written-twice'}}

def audit(lexis, root):
    r = subprocess.run([lexis, 'audit', root, '--json'], capture_output=True, text=True)
    if r.returncode: raise RuntimeError(r.stderr[:300])
    return json.loads(r.stdout)['claims']

def key(c): return (c['kind'], c['subject'], re.sub(r'\d+ lines', '', c['says']), json.dumps([(e['path'], e['text']) for e in c['exhibits']]))

def names_it(c, where):
    text = c['subject'] + ' ' + c['says'] + ' ' + ' '.join(f"{e['path']} {e['text']}" for e in c['exhibits'])
    return any(w in text for w in where[:1]) or len(where) > 1 and all(w in text for w in where[1:])

def main():
    lexis, repos, out = sys.argv[1:4]
    only = sys.argv[4:] or sorted(os.listdir(repos))
    rows = []
    for name in only:
        repo = Repo(os.path.join(repos, name)); before = {key(c) for c in audit(lexis, repo.root)}
        for kind in ['reversed', 'tangle', 'leak', 'copied-type', 'copied-directory', 'harmless']:
            for seed in range(1 if kind == 'harmless' else 6):
                got = plant(repo, kind, random.Random(f'{name}/{kind}/{seed}'))
                if not got: rows.append((name, kind, seed, 'no-site', '')); continue
                edits, new, where = got
                with tempfile.TemporaryDirectory() as tmp:
                    work = os.path.join(tmp, name)
                    shutil.copytree(repo.root, work, ignore=shutil.ignore_patterns('.git'), symlinks=True)
                    for f, t in {**edits, **new}.items():
                        p = os.path.join(work, f.lstrip('/'))
                        assert os.path.realpath(p).startswith(os.path.realpath(work) + os.sep), p
                        os.makedirs(os.path.dirname(p), exist_ok=True)
                        open(p, 'w', encoding='utf-8', newline='').write(t)
                    after = audit(lexis, work)
                fresh = [c for c in after if key(c) not in before]
                if kind == 'harmless': res = 'same' if {key(c) for c in after} == before else 'CHANGED'; note = '; '.join(c['kind'] + ' ' + c['subject'] for c in fresh)[:300]
                else:
                    hit = [c for c in fresh if c['kind'] in EXPECT[kind] and names_it(c, where)]
                    res = 'found' if hit else 'missed'
                    note = f"{' | '.join(where)} :: {', '.join(edits) or ', '.join(new)}"[:400]
                rows.append((name, kind, seed, res, note)); print(*rows[-1][:4], flush=True)
    with open(out, 'w') as o:
        o.write('repo\tkind\tseed\tresult\twhere\n'); [o.write('\t'.join(map(str, r)) + '\n') for r in rows]
    t = collections.defaultdict(collections.Counter)
    for r in rows: t[r[1]][r[3]] += 1
    for k, v in t.items(): print(k, dict(v))
if __name__ == '__main__': main()
