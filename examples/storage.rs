//! Phase 00 storage workload. The benchmark host supplies synchronous SQLite I/O.
#![cfg(any(target_arch = "wasm32", test))]
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_to_vec_zlib_with_limit};
use sha2::{Digest, Sha256};
use std::fmt::Write;

type Id = [u8; 32];
const BLOCKS: usize = 6000;
const GROUPS: usize = 256;
const LIMIT: usize = 512 * 1024;

fn hex(id: &Id) -> String {
    id.iter().fold(String::new(), |mut s, byte| {
        write!(s, "{byte:02x}").unwrap();
        s
    })
}

fn object(kind: &str, body: &[u8], put: &mut impl FnMut(&Id, &[u8])) -> Id {
    let mut raw = format!("{kind} {}\0", body.len()).into_bytes();
    raw.extend(body);
    let id = Sha256::digest(&raw).into();
    put(&id, &compress_to_vec_zlib(&raw, 6));
    id
}

fn block(i: usize, revision: usize) -> String {
    // A deterministic vocabulary keeps the text size and compressibility stable.
    let mut s = format!(
        "{{\"id\":\"{:02x}{i:04x}\",\"kind\":\"paragraph\"}}\n",
        i % GROUPS
    );
    for j in 0..25 {
        let word = if j == 0 {
            revision
        } else {
            (i * 7919 + j * 239 + i * j * 17) % 8000
        };
        write!(s, "word{word:04}{}", if j == 24 { '\n' } else { ' ' }).unwrap();
    }
    s
}

fn metadata() -> Vec<u8> {
    let tables: Vec<_> = (0..100)
        .map(|i| [[i * 4, i * 4 + 1], [i * 4 + 2, i * 4 + 3]])
        .collect();
    let comments: Vec<_> = (0..1000)
        .map(|i| serde_json::json!({"block":i*6,"text":format!("Check clause {i}")}))
        .collect();
    let positions: Vec<_> = (0..6)
        .map(|i| serde_json::json!({"source":i,"block":42,"text":format!("{} days",30+i)}))
        .collect();
    serde_json::to_vec(
        &serde_json::json!({"tables":tables,"comments":comments,"positions":positions}),
    )
    .unwrap()
}

struct Fixture {
    blocks: Vec<Id>,
    groups: Vec<Id>,
    metadata: Id,
    head: Id,
    revision: usize,
}

impl Fixture {
    fn seed(put: &mut impl FnMut(&Id, &[u8])) -> Self {
        let mut f = Self {
            blocks: (0..BLOCKS)
                .map(|i| object("blob", block(i, 0).as_bytes(), put))
                .collect(),
            groups: vec![[0; 32]; GROUPS],
            metadata: object("blob", &metadata(), put),
            head: [0; 32],
            revision: 0,
        };
        for group in 0..GROUPS {
            f.group(group, put);
        }
        f.commit(put);
        f
    }

    fn group(&mut self, group: usize, put: &mut impl FnMut(&Id, &[u8])) {
        let mut tree = Vec::new();
        for i in (group..BLOCKS).step_by(GROUPS) {
            tree.extend(format!("100644 {group:02x}{i:04x}\0").bytes());
            tree.extend(self.blocks[i]);
        }
        self.groups[group] = object("tree", &tree, put);
    }

    fn advance(&mut self, put: &mut impl FnMut(&Id, &[u8])) {
        let first = self.revision * 4;
        self.revision += 1;
        for edit in first..first + 4 {
            // 7919 and 6000 are coprime. Each of the 2000 edits hits a distinct block.
            let i = edit * 7919 % BLOCKS;
            self.blocks[i] = object("blob", block(i, self.revision).as_bytes(), put);
            self.group(i % GROUPS, put);
        }
        self.commit(put);
    }

    fn commit(&mut self, put: &mut impl FnMut(&Id, &[u8])) {
        let mut tree = Vec::new();
        for (i, id) in self.groups.iter().enumerate() {
            tree.extend(format!("40000 {i:02x}\0").bytes());
            tree.extend(id);
        }
        let mut root = b"40000 blocks\0".to_vec();
        root.extend(object("tree", &tree, put));
        root.extend(b"100644 metadata.json\0");
        root.extend(self.metadata);
        let mut body = format!("tree {}\n", hex(&object("tree", &root, put)));
        if self.revision > 0 {
            writeln!(body, "parent {}", hex(&self.head)).unwrap();
        }
        let who = format!(
            "Fixture <fixture@example.org> {} +0000",
            1700000000 + self.revision
        );
        write!(
            body,
            "author {who}\ncommitter {who}\n\nRevision {}\n",
            self.revision
        )
        .unwrap();
        self.head = object("commit", body.as_bytes(), put);
    }
}

fn read(id: Id, kind: &str, get: &mut impl FnMut(&Id) -> Vec<u8>) -> Vec<u8> {
    let raw = decompress_to_vec_zlib_with_limit(&get(&id), LIMIT).unwrap();
    assert_eq!(Id::from(Sha256::digest(&raw)), id);
    let (header, body) = raw.split_at(raw.iter().position(|b| *b == 0).unwrap() + 1);
    assert_eq!(header, format!("{kind} {}\0", body.len()).as_bytes());
    body.to_vec()
}

fn children(mut tree: &[u8]) -> Vec<Id> {
    let mut ids = Vec::new();
    while !tree.is_empty() {
        let start = tree.iter().position(|b| *b == 0).unwrap() + 1;
        let (id, rest) = tree[start..].split_at(32);
        ids.push(id.try_into().unwrap());
        tree = rest;
    }
    ids
}

fn open(head: Id, get: &mut impl FnMut(&Id) -> Vec<u8>) -> Vec<String> {
    let commit = String::from_utf8(read(head, "commit", get)).unwrap();
    let root = commit
        .lines()
        .next()
        .unwrap()
        .strip_prefix("tree ")
        .unwrap();
    let id = std::array::from_fn(|i| u8::from_str_radix(&root[2 * i..2 * i + 2], 16).unwrap());
    let entries = children(&read(id, "tree", get));
    let meta = read(entries[1], "blob", get);
    let _: serde_json::Value = serde_json::from_slice(&meta).unwrap();
    let mut blocks = vec![String::new(); BLOCKS];
    for (group, dir) in children(&read(entries[0], "tree", get))
        .into_iter()
        .enumerate()
    {
        for (offset, oid) in children(&read(dir, "tree", get)).into_iter().enumerate() {
            blocks[group + offset * GROUPS] = String::from_utf8(read(oid, "blob", get)).unwrap();
        }
    }
    blocks
}

#[cfg(target_arch = "wasm32")]
mod host {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        static BUFFER: RefCell<Vec<u8>> = RefCell::new(vec![0; LIMIT]);
        static PROJECT: RefCell<Option<Fixture>> = const { RefCell::new(None) };
        static HEAD: RefCell<Id> = const { RefCell::new([0; 32]) };
    }

    #[link(wasm_import_module = "store")]
    unsafe extern "C" {
        fn insert(id: *const u8, bytes: *const u8, len: usize);
        fn lookup(id: *const u8, bytes: *mut u8, capacity: usize) -> usize;
    }
    pub fn put(id: &Id, data: &[u8]) {
        // Host binds both slices synchronously before returning to Rust.
        unsafe { insert(id.as_ptr(), data.as_ptr(), data.len()) }
    }
    pub fn get(id: &Id) -> Vec<u8> {
        BUFFER.with_borrow_mut(|data| {
            // Host checks capacity before copying into the provided buffer.
            let len = unsafe { lookup(id.as_ptr(), data.as_mut_ptr(), data.len()) };
            assert!(len <= LIMIT);
            data[..len].to_vec()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn advance() -> *const u8 {
        PROJECT.with_borrow_mut(|state| {
            if let Some(f) = state {
                f.advance(&mut put);
            } else {
                *state = Some(Fixture::seed(&mut put));
            }
            state.as_ref().unwrap().head.as_ptr()
        })
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn head_ptr() -> *mut u8 {
        HEAD.with_borrow_mut(|id| id.as_mut_ptr())
    }

    #[unsafe(no_mangle)]
    pub extern "C" fn reopen() -> usize {
        let blocks = open(HEAD.with_borrow(|id| *id), &mut get);
        blocks
            .iter()
            .map(|b| b.lines().nth(1).unwrap().split_whitespace().count())
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[test]
    fn revisions_round_trip() {
        let mut objects = HashMap::new();
        let initial;
        let final_id;
        {
            let mut put = |id: &Id, data: &[u8]| {
                objects.insert(*id, data.to_vec());
            };
            let mut f = Fixture::seed(&mut put);
            initial = f.head;
            for _ in 0..500 {
                f.advance(&mut put);
            }
            final_id = f.head;
        }
        let mut load = |id: &Id| objects[id].clone();
        let mut expected = open(initial, &mut load);
        assert_eq!(expected.len(), BLOCKS);
        for (i, text) in expected.iter().enumerate() {
            assert_eq!(text, &block(i, 0));
        }
        for edit in 0..2000 {
            let i = edit * 7919 % BLOCKS;
            expected[i] = block(i, edit / 4 + 1);
        }
        assert_eq!(open(final_id, &mut load), expected);
        assert_eq!(hex(&final_id), include_str!("../bench/head.txt").trim());
    }

    #[test]
    #[should_panic(expected = "assertion")]
    fn wrong_hash_is_rejected() {
        let data = compress_to_vec_zlib(b"blob 1\0x", 6);
        read([0; 32], "blob", &mut |_| data.clone());
    }
}
