//! Stop a program, or let its disk fail, at each thing it writes. Linux only, with `strace`.
//!
//! A test runs itself again as a child. The child calls `ready` and does one thing. The first run
//! counts what it asks of the system. Then the child runs again for each of those, with a fault.
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    path::Path,
    process::{Command, exit},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fault {
    /// The program is stopped just before it writes.
    Stopped,
    /// Nothing more can be stored. What exists can still be read and removed.
    Full,
    /// The drive is gone: nothing can be read, stored or removed.
    Gone,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum End {
    /// The program said that it worked.
    Done,
    /// The program said that it did not work.
    Refused,
    Stopped,
}

const FOLDER: &str = "DOCGIT_STRACE_FOLDER";
const READY: &str = "docgit-is-ready";
const STORES: [&str; 11] = [
    "write",
    "pwrite64",
    "writev",
    "pwritev",
    "ftruncate",
    "fallocate",
    "openat",
    "mkdir",
    "link",
    "linkat",
    "copy_file_range",
];
const CHANGES: [&str; 7] = [
    "fsync",
    "fdatasync",
    "rename",
    "renameat",
    "renameat2",
    "unlink",
    "unlinkat",
];
const READS: [&str; 4] = ["read", "pread64", "statx", "newfstatat"];

/// The folder to work in, in the child only.
pub fn child() -> Option<std::path::PathBuf> {
    env::var_os(FOLDER).map(Into::into)
}
/// Faults can begin from here. They are counted for each thread, so this one first gets ahead of
/// the test harness, which must not meet them.
pub fn ready() {
    use std::os::unix::fs::FileExt;
    let null = fs::File::options();
    for _ in 0..200 {
        let mut file = null
            .clone()
            .read(true)
            .write(true)
            .open("/dev/null")
            .unwrap();
        let _ = (
            file.write(&[0]),
            file.read(&mut [0]),
            file.read_at(&mut [0], 0),
        );
        let _ = (file.write_at(&[0], 0), fs::metadata("/dev/null"));
    }
    let _ = fs::File::open(READY);
}
/// The child ends here, before the test harness writes anything.
pub fn end(done: bool) -> ! {
    exit(if done { 0 } else { 3 })
}

fn run(test: &str, folder: &Path, log: &Path, options: &[String]) -> End {
    let program = env::current_exe().unwrap();
    let all = [&STORES[..], &CHANGES, &READS].concat().join(",");
    let done = Command::new("strace")
        .args([
            "-f",
            "-qq",
            "-e",
            "signal=none",
            "-e",
            &format!("trace={all}"),
            "-o",
        ])
        .arg(log)
        .args(options)
        .arg(program)
        .args([test, "--exact", "--include-ignored", "--test-threads=1"])
        .env(FOLDER, folder)
        // A database can wait for a lock, but nobody else has these files.
        .output()
        .expect("strace is not installed");
    match done.status.code() {
        Some(0) => End::Done,
        Some(3) => End::Refused,
        // It passes on the signal that stopped the program.
        None | Some(137) => End::Stopped,
        code => panic!(
            "{code:?} {options:?}\n{}",
            String::from_utf8_lossy(&done.stderr)
        ),
    }
}

/// Every call after `ready`, as its name and how often it was made before, by itself and others.
fn calls(log: &Path) -> Vec<(String, BTreeMap<String, usize>)> {
    let text = fs::read_to_string(log).unwrap();
    let ready = text.lines().find(|line| line.contains(READY)).unwrap();
    let who = ready.split_whitespace().next().unwrap();
    let mut counts = BTreeMap::new();
    let mut out = Vec::new();
    let mut begun = false;
    for line in text.lines() {
        let mut words = line.splitn(2, char::is_whitespace);
        if words.next() != Some(who) {
            continue;
        }
        let Some((name, rest)) = words.next().unwrap_or("").trim_start().split_once('(') else {
            continue;
        };
        if !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
            continue;
        }
        // Opening to read stores nothing.
        let writes = name != "openat" || rest.contains("O_CREAT");
        if begun && writes && !READS.contains(&name) {
            out.push((name.to_owned(), counts.clone()));
        }
        *counts.entry(name.to_owned()).or_insert(0) += 1;
        begun |= line == ready;
    }
    out
}

/// Do `test` once for each write and each fault. `set` prepares a folder. `check` is told how it
/// ended, and looks at what is left.
pub fn each(
    test: &str,
    root: &Path,
    set: impl Fn(&Path) + Sync,
    check: impl Fn(&Path, Fault, End) + Sync,
) {
    let first = root.join("first");
    fs::create_dir_all(&first).unwrap();
    set(&first);
    let log = root.join("first.log");
    assert_eq!(run(test, &first, &log, &[]), End::Done);
    let calls = calls(&log);
    assert!(calls.len() > 3, "{}", calls.len());
    let faults = [Fault::Stopped, Fault::Full, Fault::Gone];
    let cases: Vec<_> = (faults.iter())
        .flat_map(|fault| calls.iter().map(move |call| (*fault, call)))
        .collect();
    let (next, stopped, refused) = (
        AtomicUsize::new(0),
        AtomicUsize::new(0),
        AtomicUsize::new(0),
    );
    let work = || {
        while let Some((fault, (name, before))) = cases.get(next.fetch_add(1, Relaxed)) {
            let at = next.fetch_add(0, Relaxed);
            let folder = root.join(format!(
                "{fault:?}-{name}-{}-{at}",
                before.get(name).unwrap_or(&0)
            ));
            fs::create_dir_all(&folder).unwrap();
            set(&folder);
            let nth = |name: &str| before.get(name).unwrap_or(&0) + 1;
            let from = |names: &[&str], error: &str| -> Vec<String> {
                let one = |n: &&str| format!("inject={n}:error={error}:when={}+", nth(n));
                names.iter().map(one).collect()
            };
            let mut inject = match fault {
                Fault::Stopped => vec![format!("inject={name}:signal=KILL:when={}", nth(name))],
                // A file that is there can still be opened, so only its writes fail.
                Fault::Full => from(
                    &STORES
                        .iter()
                        .copied()
                        .filter(|n| *n != "openat")
                        .collect::<Vec<_>>(),
                    "ENOSPC",
                ),
                Fault::Gone => from(&[&STORES[..], &CHANGES, &READS].concat(), "EIO"),
            };
            inject = inject.into_iter().flat_map(|i| ["-e".into(), i]).collect();
            let end = run(test, &folder, &folder.with_extension("log"), &inject);
            match end {
                End::Stopped => stopped.fetch_add(1, Relaxed),
                End::Refused => refused.fetch_add(1, Relaxed),
                End::Done => 0,
            };
            assert_eq!(end == End::Stopped, *fault == Fault::Stopped, "{folder:?}");
            println!("{test}: {fault:?} {name} {} {end:?}", nth(name));
            check(&folder, *fault, end);
            fs::remove_dir_all(&folder).unwrap();
        }
    };
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(2, |n| n.get()) {
            scope.spawn(work);
        }
    });
    let counted = [&stopped, &refused].map(|n| n.load(Relaxed));
    assert_eq!(counted[0], calls.len());
    assert!(counted[1] > 0);
    println!(
        "{test}: {} writes, refused {} times",
        calls.len(),
        counted[1]
    );
}
