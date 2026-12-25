#!/usr/bin/env python3
"""Can a clause be removed for good? Builds small projects, removes one clause, then searches the raw file.

The projects follow docs/ARCHITECTURE.md: Git objects in SQLite, two branches, a merge, an annotated tag,
decisions, positions, a returned DOCX, a receipt, private notes, a deleted branch in the log and a working copy.
It tests the rules, not their final implementation. All text is synthetic.
Needs Python 3.9 and git with SHA-256. Run: python3 removal_model.py [number of random projects]
"""
import hashlib, io, json, os, random, re, sqlite3, subprocess, sys, tempfile, zipfile, zlib

GONE = '[removed]'
SCHEMA = '''
create table object(id blob primary key, kind text, size integer, data blob);
create table ref(name text primary key, target blob);
create table operation(id integer primary key, time text, kind text, who text);
create table ref_log(operation integer, name text, before blob, after blob);
create table working(branch text, path text, data blob, primary key(branch, path));
create table excluded(branch text, item text, primary key(branch, item));
create table cache(key text primary key, value blob);
create table identity(old blob primary key, new blob);
'''
TREE, FILE = '40000', '100644'


# ---- a small store --------------------------------------------------------

class Project:
    def __init__(self, path):
        self.path = path
        self.db = sqlite3.connect(path)
        if not self.db.execute('select count(*) from sqlite_master').fetchone()[0]:
            self.db.executescript(SCHEMA)

    def put(self, kind, body):
        raw = f'{kind} {len(body)}'.encode() + b'\0' + body
        oid = hashlib.sha256(raw).digest()
        self.db.execute('insert or ignore into object values(?,?,?,?)', (oid, kind, len(body), zlib.compress(raw, 6)))
        return oid

    def get(self, oid):
        kind, data = self.db.execute('select kind, data from object where id=?', (oid,)).fetchone()
        raw = zlib.decompress(data)
        assert hashlib.sha256(raw).digest() == oid, 'damaged object'
        return kind, raw.split(b'\0', 1)[1]

    def write_tree(self, files):
        """files: path -> bytes."""
        here, below = [], {}
        for path, data in files.items():
            top, _, rest = path.partition('/')
            if rest:
                below.setdefault(top, {})[rest] = data
            else:
                here.append((FILE, top, self.put('blob', data)))
        here += [(TREE, name, self.write_tree(inner)) for name, inner in below.items()]
        here.sort(key=lambda e: e[1] + ('/' if e[0] == TREE else ''))
        return self.put('tree', b''.join(f'{m} {n}'.encode() + b'\0' + o for m, n, o in here))

    def read_tree(self, oid, prefix=''):
        out, body = {}, self.get(oid)[1]
        while body:
            head, body = body.split(b'\0', 1)
            child, body = body[:32], body[32:]
            mode, name = head.decode().split(' ', 1)
            if mode == TREE:
                out.update(self.read_tree(child, prefix + name + '/'))
            else:
                out[prefix + name] = self.get(child)[1]
        return out

    def commit(self, files, parents, message, when):
        who = f'Source <> {1700000000 + when} +0000'
        lines = [f'tree {self.write_tree(files).hex()}', *(f'parent {p.hex()}' for p in parents), f'author {who}', f'committer {who}']
        return self.put('commit', ('\n'.join(lines) + '\n\n' + message).encode())

    def refs(self):
        return dict(self.db.execute('select name, target from ref'))

    def move(self, name, target, kind='commit'):
        before = self.refs().get(name)
        op = self.db.execute('insert into operation(time, kind, who) values(?,?,?)', ('2026-01-01', kind, 'Chair')).lastrowid
        self.db.execute('insert into ref_log values(?,?,?,?)', (op, name, before, target))
        if target:
            self.db.execute('insert or replace into ref values(?,?)', (name, target))
        else:
            self.db.execute('delete from ref where name=?', (name,))


def split_commit(body):
    head, message = body.decode().split('\n\n', 1)
    lines = [line.split(' ', 1) for line in head.split('\n')]
    return lines, message


# ---- removing -------------------------------------------------------------

def docx_text(data):
    """A word can be spread over several runs, so compare the text and not the XML."""
    with zipfile.ZipFile(io.BytesIO(data)) as z:
        return ' '.join(re.sub('<[^>]+>', '', z.read(n).decode('utf8', 'replace')) for n in z.namelist())


class Removal:
    """Rewrites every version of one block, and any copy of its words elsewhere."""

    def __init__(self, project, block):
        self.old, self.block, self.texts, self.map = project, block, set(), {}
        # Every wording this clause ever had, in any commit, position, alternative or decision.
        for tree in self.trees():
            for path, data in project.read_tree(tree).items():
                self.learn(path, data)
        for path, data in project.db.execute('select path, data from working'):
            self.learn(path, data)
        self.texts.discard('')

    def trees(self):
        for oid, kind in self.old.db.execute('select id, kind from object').fetchall():
            if kind == 'commit':
                yield bytes.fromhex(split_commit(self.old.get(oid)[1])[0][0][1])

    def owns(self, path):
        """Files that belong to this block: its text, points, decisions and positions."""
        return any(re.split(r'[./]', part)[0] == self.block for part in path.split('/'))

    def learn(self, path, data):
        if not self.owns(path):
            return
        text = data.decode()
        if path.startswith('blocks/'):
            self.texts.add(text.split('\n', 1)[1].strip())
        elif path.startswith('decisions/'):
            self.texts.add(json.loads(text)['words'])
        elif path.startswith(('points/', 'positions/')) and not path.endswith('point.json'):
            self.texts.add(text.strip())

    def clean(self, text):
        for t in sorted(self.texts, key=len, reverse=True):
            text = text.replace(t, GONE).replace(json.dumps(t)[1:-1], GONE)
            text = text.replace(json.dumps(t, ensure_ascii=False)[1:-1], GONE)
        return text

    def file(self, path, data):
        """The new content of one file, or None to leave it out."""
        if self.owns(path):
            return None
        if path.startswith('import/') and path.endswith('.docx'):
            # A received file cannot be edited safely. It goes, and the record says so.
            if any(t in docx_text(data) for t in self.texts):
                return None
        if path.startswith('assets/') or path.endswith('.docx'):
            return data
        text = data.decode()
        if path.startswith('sections/'):
            section = json.loads(text)
            section['blocks'] = [b for b in section['blocks'] if b != self.block]
            text = json.dumps(section, sort_keys=True, ensure_ascii=False)
        if path.startswith('exports/'):
            receipt = json.loads(text)
            receipt['blocks'].pop(self.block, None)
            receipt['commit'] = self.new(bytes.fromhex(receipt['commit'])).hex()
            text = json.dumps(receipt, sort_keys=True, ensure_ascii=False)
        return self.clean(text).encode()

    def files(self, tree):
        old = self.old.read_tree(tree)
        out = {p: n for p, d in old.items() if (n := self.file(p, d)) is not None}
        if 'import/record.json' in out and any(p.endswith('.docx') and p not in out for p in old):
            record = json.loads(out['import/record.json'])
            record['original'] = 'removed'
            out['import/record.json'] = json.dumps(record, sort_keys=True).encode()
        return out

    def new(self, oid):
        """The identity a commit or a tag has after the removal. Parents and trailers first."""
        if oid is None:
            return None
        if oid not in self.map:
            kind, body = self.old.get(oid)
            lines, message = split_commit(body)
            follow = lambda m: m[1] + self.new(bytes.fromhex(m[2])).hex()
            message = re.sub(r'(?m)^(DocGit-(?:Taken|Picked): )([0-9a-f]{64})', follow, self.clean(message))
            for line in lines:
                if line[0] == 'tree':
                    line[1] = self.out.write_tree(self.files(bytes.fromhex(line[1]))).hex()
                elif line[0] in ('parent', 'object'):
                    line[1] = self.new(bytes.fromhex(line[1])).hex()
            self.map[oid] = self.out.put(kind, ('\n'.join(' '.join(x) for x in lines) + '\n\n' + message).encode())
        return self.map[oid]

    def run(self, stop=None):
        """Write a clean file beside the old one, check it, then put it in its place in one step."""
        path, beside = self.old.path, self.old.path + '.new'
        if os.path.exists(beside):
            os.remove(beside)
        self.out = Project(beside)
        old, new = self.old.db, self.out.db
        if stop == 'start':
            raise InterruptedError
        for name, target in old.execute('select name, target from ref').fetchall():
            new.execute('insert into ref values(?,?)', (name, self.new(target)))
        new.executemany('insert into operation values(?,?,?,?)', old.execute('select * from operation'))
        for op, name, before, after in old.execute('select * from ref_log').fetchall():
            # Deleted branches can still be restored, so they are rewritten too.
            new.execute('insert into ref_log values(?,?,?,?)', (op, name, self.new(before), self.new(after)))
        for branch, file, data in old.execute('select * from working').fetchall():
            if (data := self.file(file, data)) is not None:
                new.execute('insert into working values(?,?,?)', (branch, file, data))
        for branch, item in old.execute('select * from excluded').fetchall():
            if not self.owns(item):
                new.execute('insert into excluded values(?,?)', (branch, item))
        # Commits only. The old hash of the text itself would let anyone confirm a guess.
        new.executemany('insert or ignore into identity values(?,?)', self.map.items())
        for a, b in old.execute('select old, new from identity').fetchall():
            new.execute('insert or replace into identity values(?,?)', (a, self.map.get(b, b)))
        new.commit()
        if stop == 'written':
            raise InterruptedError
        assert new.execute('pragma integrity_check').fetchone() == ('ok',)
        new.close()
        old.close()
        assert not search(beside, self.texts), 'the text is still in the new file'
        os.replace(beside, path)
        return Project(path)


# ---- looking for what is left ---------------------------------------------

def search(path, texts):
    """Look in the raw bytes, and in every compressed stream found at any offset, live or not."""
    raw = open(path, 'rb').read()
    forms = {f for t in texts for f in (t.encode(), json.dumps(t)[1:-1].encode(), t.encode('utf-16-le'))}
    found = {'plain' for f in forms if f in raw}
    for magic, bits in ((b'\x78', zlib.MAX_WBITS), (b'PK\x03\x04', -zlib.MAX_WBITS)):
        at = raw.find(magic)
        while at >= 0:
            start = at
            if bits < 0:  # a zip entry stored as it is
                start += 30 + int.from_bytes(raw[at + 26:at + 28], 'little') + int.from_bytes(raw[at + 28:at + 30], 'little')
            try:
                # A large object is cut into database pages. The part before the cut is still readable.
                body = zlib.decompressobj(bits).decompress(raw[start:start + 65536])
            except zlib.error:
                body = partial(raw[start:start + 4096], bits)
            if any(f in body for f in forms):
                found.add('compressed')
            if b'PK\x03\x04' in body:
                try:
                    if any(t in docx_text(body[body.index(b'PK\x03\x04'):]) for t in texts):
                        found.add('received file')
                except zipfile.BadZipFile:
                    pass
            at = raw.find(magic, at + 1)
    return found


def partial(data, bits):
    engine, out = zlib.decompressobj(bits), b''
    try:
        for i in range(0, len(data), 16):
            out += engine.decompress(data[i:i + 16])
    except zlib.error:
        pass
    return out


# ---- projects to remove from ----------------------------------------------

def docx(texts):
    """Split each text over two runs, as word processors often do."""
    runs = ''.join(f'<w:p><w:r><w:t>{t[:7]}</w:t></w:r><w:r><w:t>{t[7:]}</w:t></w:r></w:p>' for t in texts)
    out = io.BytesIO()
    with zipfile.ZipFile(out, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr('word/document.xml', f'<w:document><w:body>{runs}</w:body></w:document>')
    return out.getvalue()


def dump(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False).encode()


def build(path, seed):
    rnd, p = random.Random(seed), Project(path)
    ids = [hashlib.md5(f'{seed}.{i}'.encode()).hexdigest()[:16] for i in range(12)]
    target, others = ids[0], ids[1:]
    vocabulary = 'délai paiement parties accord versement clause annexe preuve rapport ferry garden library'.split()
    clock = iter(range(10_000))
    phrase = lambda: f'Clause {next(clock)} : ' + ' '.join(rnd.choice(vocabulary) for _ in range(6)) + ' «\u00a0fin\u00a0».'
    block = lambda i, text: (f'{{"id":"{i}","kind":"paragraph"}}\n{text}\n').encode()
    where = lambda i: f'blocks/{i[:2]}/{i}'
    secrets = [phrase() for _ in range(7)]
    first, second, council, assembly, draft, parked, compromise = secrets

    order = ids[:]
    rnd.shuffle(order)
    files = {'docgit.json': dump({'version': 1}), 'assets/logo': bytes(rnd.randrange(256) for _ in range(300)), 'outline': b's1\ns2\n',
             'sections/s1': dump({'heading': 'A', 'blocks': order[:6]}), 'sections/s2': dump({'heading': 'B', 'blocks': order[6:]})}
    files.update({where(i): block(i, phrase()) for i in others})
    files[where(target)] = block(target, first)
    head = p.commit(files, [], 'Start\n', next(clock))
    p.move('refs/heads/main', head)
    history = [head]
    for _ in range(rnd.randint(1, 5)):
        i = rnd.choice(others)
        files = {**files, where(i): block(i, phrase())}
        head = p.commit(files, [head], 'Edit\n', next(clock))
        history.append(head)
    # The clause changes, and someone quotes it in a message, a discussion and another clause.
    quoting = others[0]
    files = {**files, where(target): block(target, second), 'threads/t1': dump({'block': others[1], 'text': f'Compare with: {second}'}),
             where(quoting): block(quoting, 'As agreed, ' + second)}
    head = p.commit(files, [head], f'Session 1\n\nWe now have: {second}\n', next(clock))
    p.move('refs/heads/main', head)
    sent = head
    receipt = {'commit': sent.hex(), 'blocks': {i: files[where(i)].decode().split('\n')[1] for i in ids}}
    side = p.commit({'exports/r1.json': dump(receipt)}, [], 'Receipt\n', next(clock))
    p.move('refs/docgit/exports', side)
    p.move('refs/docgit/private', p.commit({'notes/n1': f'Do not concede: {second}'.encode()}, [], 'Note\n', next(clock)))
    # The Council returns a file that holds the clause.
    theirs = {**files, where(target): block(target, council), f'positions/{target}.text': council.encode(),
              f'positions/{others[2]}.text': phrase().encode(), 'import/original.docx': docx([council, phrase()]),
              'import/record.json': dump({'file': 'council.docx', 'start': 'refs/tags/session-1'})}
    returned = p.commit(theirs, [history[0], sent], 'Council\n\nDocGit-Kind: import\n', next(clock))
    p.move('refs/heads/council', returned, 'import')
    # Taken in, then settled. The other decision must survive.
    files = {**files, f'points/{target}.text/point.json': b'{"state":"settled"}', f'points/{target}.text/base': second.encode(),
             f'points/{target}.text/alt/council': council.encode(), f'points/{target}.text/alt/assembly': assembly.encode(),
             f'decisions/{target}.text': dump({'state': 'settled', 'words': compromise, 'source': 'own'}),
             f'decisions/{others[2]}.text': dump({'state': 'settled', 'words': 'Ten days.', 'source': 'council'})}
    head = p.commit(files, [head, returned], f'Session 2\n\nDocGit-Kind: take-in\nDocGit-Taken: {returned.hex()}\n', next(clock))
    p.move('refs/heads/main', head)
    tag = p.put('tag', f'object {head.hex()}\ntype commit\ntag session-2\ntagger Chair <> 1700000000 +0000\n\nFinal: {council}\n'.encode())
    p.move('refs/tags/session-2', tag, 'tag')
    # A branch that was deleted but can still be restored, and an object nothing points to.
    idea = p.commit({**files, where(target): block(target, parked)}, [head], 'Idea\n', next(clock))
    p.move('refs/heads/idea', idea)
    p.move('refs/heads/idea', None, 'delete')
    p.commit({**files, where(target): block(target, second)}, [sent], 'Abandoned\n', next(clock))
    p.db.execute('insert into working values(?,?,?)', ('main', where(target), block(target, draft)))
    p.db.execute('insert into working values(?,?,?)', ('main', where(others[3]), block(others[3], phrase())))
    p.db.execute('insert into excluded values(?,?)', ('main', f'{target}.text'))
    p.db.execute('insert into excluded values(?,?)', ('main', f'{others[3]}.text'))
    p.db.execute('insert into cache values(?,?)', ('diff', f'{second} {council}'.encode()))
    p.db.commit()
    return p, target, set(secrets)


# ---- checks ---------------------------------------------------------------

def history(p):
    """Every commit that can be reached or restored, with its files and parents."""
    todo = [t for t in p.refs().values()] + [t for r in p.db.execute('select before, after from ref_log') for t in r if t]
    seen = {}
    while todo:
        oid = todo.pop()
        if oid in seen:
            continue
        lines, message = split_commit(p.get(oid)[1])
        up = [bytes.fromhex(v) for k, v in lines if k in ('parent', 'object')]
        tree = [bytes.fromhex(v) for k, v in lines if k == 'tree']
        seen[oid] = (up, p.read_tree(tree[0]) if tree else {}, message, [x for x in lines if x[0] in ('author', 'committer', 'tagger', 'tag')])
        todo += up
    return seen


def fsck(p, folder):
    repo = os.path.join(folder, 'export.git')
    git = lambda *a: subprocess.run(['git', '-C', repo, *a], check=True, capture_output=True, text=True).stdout
    subprocess.run(['git', 'init', '-q', '--bare', '--object-format=sha256', repo], check=True)
    for oid, data in p.db.execute('select id, data from object'):
        os.makedirs(f'{repo}/objects/{oid.hex()[:2]}', exist_ok=True)
        with open(f'{repo}/objects/{oid.hex()[:2]}/{oid.hex()[2:]}', 'wb') as f:
            f.write(data)
    for name, target in p.refs().items():
        git('update-ref', name, target.hex())
    git('symbolic-ref', 'HEAD', 'refs/heads/main')
    git('fsck', '--strict', '--no-progress')
    return git('log', '--all', '-p', '--no-textconv')


def check(before, after, target, secrets, names):
    ids = dict(after.db.execute('select old, new from identity'))
    now = history(after)
    assert {ids[o] for o in before} == set(now) and len(set(ids.values())) == len(ids)
    for old, (up, files, message, people) in before.items():
        new_up, new_files, new_message, new_people = now[ids[old]]
        assert [ids[u] for u in up] == new_up and people == new_people
        for path, data in files.items():
            holds = target in path or any(s.encode() in data for s in secrets) or path.startswith(('sections/', 'exports/', 'import/'))
            if holds:
                assert not any(s.encode() in new_files.get(path, b'') for s in secrets)
            else:
                assert new_files[path] == data, f'{path} changed'
        order = [b for s in ('s1', 's2') if f'sections/{s}' in files for b in json.loads(files[f'sections/{s}'])['blocks']]
        new_order = [b for s in ('s1', 's2') if f'sections/{s}' in files for b in json.loads(new_files[f'sections/{s}'])['blocks']]
        assert new_order == [b for b in order if b != target]
        if 'import/original.docx' in files:
            assert 'import/original.docx' not in new_files and json.loads(new_files['import/record.json'])['original'] == 'removed'
        if 'exports/r1.json' in files:
            assert bytes.fromhex(json.loads(new_files['exports/r1.json'])['commit']) in now
        if 'DocGit-Taken' in message:
            assert bytes.fromhex(re.search('Taken: (.*)', new_message)[1]) in now
    assert set(after.refs()) == names
    assert after.db.execute('select count(*) from working').fetchone() == (1,)
    assert after.db.execute('select count(*) from excluded').fetchone() == (1,)


def one(seed, folder, git):
    path = os.path.join(folder, f'{seed}.docgit')
    p, target, secrets = build(path, seed)
    before, names = history(p), set(p.refs())
    assert search(path, secrets) == {'plain', 'compressed', 'received file'}, 'the search must find the text first'
    if git:
        # The obvious way: delete the rows. The text stays in the free pages of the file.
        naive = os.path.join(folder, 'naive.docgit')
        copy = sqlite3.connect(naive)
        p.db.backup(copy)
        copy.executescript('pragma secure_delete=off; delete from object; delete from working; delete from cache;')
        copy.close()
        assert search(naive, secrets), 'deleting rows was expected to leave the text behind'
        old = open(path, 'rb').read()
        for stop in ('start', 'written'):
            try:
                Removal(p, target).run(stop)
                raise AssertionError('not interrupted')
            except InterruptedError:
                assert open(path, 'rb').read() == old, 'an interruption changed the project'
    removal = Removal(p, target)
    assert removal.texts == secrets, 'a wording was missed'
    after = removal.run()
    assert not search(path, secrets) and os.listdir(folder).count(f'{seed}.docgit.new') == 0
    check(before, after, target, secrets, names)
    if git:
        log = fsck(after, folder)
        assert not any(s in log for s in secrets)
    after.db.close()
    return len(before)


if __name__ == '__main__':
    runs = int(sys.argv[1]) if len(sys.argv) > 1 else 40
    with tempfile.TemporaryDirectory() as folder:
        commits = sum(one(seed, folder, seed == 0) for seed in range(runs))
    print(f'{runs} projects, {commits} commits and tags rewritten. No wording found in any file. Everything else is unchanged.')
    print('Deleting rows alone leaves the text in the file. An interrupted removal leaves the project as it was.')
