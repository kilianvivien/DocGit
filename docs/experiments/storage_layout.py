#!/usr/bin/env python3
"""Which tree layout keeps history small? Writes the PRD's large fixture as Git objects.

150,000 words in 6,000 blocks and 300 sections, 500 commits of 12 edited blocks each, random synthetic words.
Needs Python 3.9 and git. Run: python3 storage_layout.py [sha256|sha1]
"""
import hashlib, os, random, sqlite3, subprocess, sys, tempfile, time, zlib

HASH = sys.argv[1] if len(sys.argv) > 1 else 'sha256'
BLOCKS, SECTIONS, COMMITS, EDITS = 6000, 300, 500, 12
random.seed(1)
WORDS = [''.join(random.choice('abcdefghijklmnopqrstuvwxyz') for _ in range(random.randint(2, 11))) for _ in range(8000)]


class Store:
    """Git's object encoding in one SQLite table."""
    def __init__(self, path):
        self.db = sqlite3.connect(path)
        self.db.execute('pragma synchronous=full')
        self.db.execute('create table object(id blob primary key, kind text, size int, data blob)')

    def put(self, kind, body):
        raw = f'{kind} {len(body)}'.encode() + b'\0' + body
        oid = hashlib.new(HASH, raw).digest()
        self.db.execute('insert or ignore into object values(?,?,?,?)', (oid, kind, len(body), zlib.compress(raw, 6)))
        return oid

    def tree(self, entries):
        # Git sorts entries by name, with directories compared as if they ended in a slash.
        rows = sorted(entries, key=lambda e: e[1] + ('/' if e[0] == '40000' else ''))
        return self.put('tree', b''.join(f'{m} {n}'.encode() + b'\0' + o for m, n, o in rows))


def block(i, words):
    return ('{"id":"%s","kind":"paragraph"}\n%s\n' % (i, ' '.join(words))).encode()


def run(layout, folder):
    random.seed(2)
    path = os.path.join(folder, layout + '.docgit')
    s = Store(path)
    ids = [hashlib.md5(str(i).encode()).hexdigest()[:16] for i in range(BLOCKS)]
    text = {i: [random.choice(WORDS) for _ in range(25)] for i in ids}
    home = {i: n * SECTIONS // BLOCKS for n, i in enumerate(ids)}
    blob = {i: s.put('blob', block(i, text[i])) for i in ids}
    groups = {}
    key = {'flat': lambda i: 'all', 'section': lambda i: '%04d' % home[i], 'fanout': lambda i: i[:2]}[layout]
    for i in ids:
        groups.setdefault(key(i), []).append(i)
    order = s.put('blob', '\n'.join(ids).encode())
    sub = {g: s.tree([('100644', i, blob[i]) for i in m]) for g, m in groups.items()}
    parent, times = None, []
    for n in range(COMMITS + 1):
        t = time.perf_counter()
        if n:
            touched = random.sample(ids, EDITS)
            for i in touched:
                text[i][random.randrange(25)] = random.choice(WORDS)
                blob[i] = s.put('blob', block(i, text[i]))
            for g in {key(i) for i in touched}:
                sub[g] = s.tree([('100644', i, blob[i]) for i in groups[g]])
        blocks = s.tree([('40000', g, o) for g, o in sub.items()])
        root = s.tree([('40000', 'blocks', blocks), ('100644', 'order', order)])
        head = f'tree {root.hex()}\n' + (f'parent {parent.hex()}\n' if parent else '')
        parent = s.put('commit', (head + f'author A <a@example.org> {1700000000 + n} +0000\ncommitter A <a@example.org> {1700000000 + n} +0000\n\nCommit {n}\n').encode())
        s.db.commit()
        times.append((time.perf_counter() - t) * 1000)
    count, = s.db.execute('select count(*) from object').fetchone()
    times = sorted(times[1:])
    return s, path, parent, count, os.path.getsize(path) / 1e6, times[int(len(times) * .95)]


def export(s, head, folder, layout):
    """Write the same objects as an ordinary repository and let Git judge them."""
    repo = os.path.join(folder, layout + '.git')
    git = lambda *a: subprocess.run(['git', '-C', repo, *a], check=True, capture_output=True, text=True).stdout
    subprocess.run(['git', 'init', '-q', '--bare', '--object-format=' + HASH, repo], check=True)
    for oid, data in s.db.execute('select id, data from object'):
        h = oid.hex()
        os.makedirs(f'{repo}/objects/{h[:2]}', exist_ok=True)
        with open(f'{repo}/objects/{h[:2]}/{h[2:]}', 'wb') as f:
            f.write(data)
    git('update-ref', 'refs/heads/main', head.hex())
    git('symbolic-ref', 'HEAD', 'refs/heads/main')
    git('fsck', '--strict')
    commits = git('rev-list', '--count', 'main').strip()
    git('repack', '-adq')
    pack = sum(os.path.getsize(f'{repo}/objects/pack/{f}') for f in os.listdir(f'{repo}/objects/pack')) / 1e6
    return commits, pack


with tempfile.TemporaryDirectory() as folder:
    print(f'{HASH}, {BLOCKS} blocks, {COMMITS} commits of {EDITS} edits')
    print('layout    objects  SQLite MB  commit ms p95  git fsck  commits  packed MB')
    for layout in ('flat', 'fanout', 'section'):
        s, path, head, count, size, p95 = run(layout, folder)
        commits, pack = export(s, head, folder, layout)
        print(f'{layout:9} {count:7}  {size:9.1f}  {p95:13.1f}  {"ok":>8}  {commits:>7}  {pack:9.1f}')
