//! The map must never show a line, a departure or a merge that did not happen.
use docgit_core::{
    map::{Link, Map, map},
    store::{Files, Id, Memory, Signature, Store},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::atomic::{AtomicU64, Ordering::Relaxed},
};

type Project = Store<Memory>;

fn who(time: i64) -> Signature {
    Signature {
        name: "Chair".into(),
        time,
        offset: 0,
    }
}

fn start() -> Project {
    let files = Files::from([("a".to_owned(), b"0".to_vec())]);
    Store::create(Memory::default(), &files, &who(1), "0\n").unwrap()
}

/// Save a text that no other commit has.
fn write(s: &mut Project, branch: &str) {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    let text = COUNT.fetch_add(1, Relaxed).to_string().into_bytes();
    s.save(branch, &[("a".to_owned(), Some(text))].into())
        .unwrap();
}

fn commit(s: &mut Project, branch: &str, taken: &[Id], n: i64) -> Id {
    write(s, branch);
    let next = s.candidate(branch, taken).unwrap();
    s.commit(&next, &who(n), &who(n), &format!("{n}\n"))
        .unwrap()
}

/// Everything the map says, checked against the commits themselves.
fn check(s: &Project) -> Map {
    let m = map(s).unwrap();
    let roots: Vec<_> = (s.branches().unwrap().into_values())
        .chain(s.tags().unwrap().into_values())
        .collect();
    let all: BTreeSet<_> = s.history(&roots).unwrap().iter().map(|c| c.0).collect();
    let shown: BTreeSet<_> = m.stations.iter().map(|s| s.id).collect();
    assert_eq!((shown.len(), &shown), (m.stations.len(), &all));
    let at: BTreeMap<_, _> = (m.stations.iter().enumerate())
        .map(|(i, s)| (s.id, i))
        .collect();
    let mut last: Vec<Option<usize>> = vec![None; m.lines.len()];
    let mut expected = BTreeSet::new();
    for (i, station) in m.stations.iter().enumerate() {
        let commit = s.commit_at(station.id).unwrap();
        let parents: Vec<_> = commit.parents.iter().map(|p| at[p]).collect();
        assert!(
            parents.iter().all(|p| *p < i),
            "a parent stands to the right"
        );
        // Two stations that follow each other on a line are parent and child.
        let before = last[station.line].replace(i);
        if before.is_some() {
            assert_eq!(before, parents.first().copied(), "a rail joins strangers");
        }
        for (n, p) in parents.into_iter().enumerate() {
            if !(n == 0 && before.is_some()) {
                expected.insert((p, i, n == 0));
            }
        }
    }
    let links: BTreeSet<_> = m.links.iter().map(|l| (l.from, l.to, l.start)).collect();
    assert_eq!(links.len(), m.links.len());
    assert_eq!(links, expected);
    for link in &m.links {
        let line = m.stations[link.from].line;
        let passed = (link.from + 1..link.to).any(|i| m.stations[i].line == line);
        // Leaving from the rail would show the wrong station once the line has moved on.
        assert_eq!(link.track > 0, passed);
        let same = |o: &&Link| m.stations[o.from].line == line && o.track == link.track;
        for other in m
            .links
            .iter()
            .filter(same)
            .filter(|o| link.track > 0 && *o != link)
        {
            assert!(
                other.to < link.from || link.to < other.from,
                "links overlap"
            );
        }
    }
    let live: BTreeSet<_> = m
        .lines
        .iter()
        .filter(|l| l.live)
        .map(|l| l.name.clone())
        .collect();
    assert_eq!(live, s.branches().unwrap().into_keys().collect());
    assert_eq!(live.len(), m.lines.iter().filter(|l| l.live).count());
    m
}

fn drawn(m: &Map) -> Vec<(String, String)> {
    (m.stations.iter())
        .map(|s| (s.commit.message.trim().into(), m.lines[s.line].name.clone()))
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    (list.iter())
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
}

#[test]
fn a_negotiation_is_drawn_as_it_happened() {
    let mut s = start();
    let first = s.branches().unwrap()["main"];
    s.branch("council", first, &who(2)).unwrap();
    s.branch("compromise", first, &who(2)).unwrap();
    commit(&mut s, "main", &[], 3);
    let c = commit(&mut s, "council", &[], 4);
    commit(&mut s, "compromise", &[], 5);
    commit(&mut s, "compromise", &[c], 6);
    commit(&mut s, "council", &[], 7);
    s.branch("idea", first, &who(8)).unwrap();
    commit(&mut s, "idea", &[], 9);
    s.branch("empty", c, &who(10)).unwrap();
    let m = check(&s);
    let names: Vec<_> = m.lines.iter().map(|l| &*l.name).collect();
    assert_eq!(names, ["main", "council", "compromise", "idea", "empty"]);
    let expected = [
        ("0", "main"),
        ("3", "main"),
        ("4", "council"),
        ("5", "compromise"),
        ("6", "compromise"),
        ("7", "council"),
        ("9", "idea"),
    ];
    assert_eq!(drawn(&m), pairs(&expected));
    let link = |from, to, start, track| Link {
        from,
        to,
        start,
        track,
    };
    // Three lines leave the first commit after `main` has moved on, each on its own track.
    let expected = [
        link(0, 2, true, 1),
        link(0, 3, true, 2),
        link(2, 4, false, 0),
        link(0, 6, true, 3),
    ];
    assert_eq!(m.links, expected);
}

#[test]
fn lines_follow_renamed_deleted_and_returned_branches() {
    let mut s = start();
    let first = s.branches().unwrap()["main"];
    s.branch("talks", first, &who(2)).unwrap();
    let a = commit(&mut s, "talks", &[], 3);
    s.rename_branch("talks", "council", &who(4)).unwrap();
    commit(&mut s, "council", &[], 5);
    assert_eq!(
        drawn(&check(&s))[1..],
        pairs(&[("3", "council"), ("5", "council")])
    );

    // Its commits stay on their own line once merged, even when the name is used again.
    let last = s.branches().unwrap()["council"];
    commit(&mut s, "main", &[last], 6);
    let deleted = s.delete_branch("council", &who(7)).unwrap();
    let m = check(&s);
    assert_eq!((m.lines.len(), m.lines[1].live), (2, false));
    s.branch("council", first, &who(8)).unwrap();
    let m = check(&s);
    assert_eq!(m.lines.iter().filter(|l| l.name == "council").count(), 2);
    s.delete_branch("council", &who(9)).unwrap();
    s.undo(deleted, &who(10)).unwrap();
    let m = check(&s);
    assert_eq!((m.lines.len(), m.lines[1].live), (2, true));

    // A branch that moves back leaves its later commit to the branch that still holds it.
    s.branch("keep", last, &who(11)).unwrap();
    let kept = commit(&mut s, "council", &[], 12);
    s.branch("holder", kept, &who(13)).unwrap();
    let step = s.operations().unwrap();
    let step = step.iter().rfind(|o| o.kind == "commit").unwrap().id;
    s.undo(step, &who(14)).unwrap();
    commit(&mut s, "council", &[], 15);
    check(&s);

    // Only a tag still holds these commits.
    s.tag("old", a, &who(16)).unwrap();
    for name in ["council", "holder", "keep"] {
        s.delete_branch(name, &who(17)).unwrap();
        check(&s);
    }
}

#[test]
fn a_returned_branch_is_the_one_that_was_deleted() {
    let mut s = start();
    let first = s.branches().unwrap()["main"];
    s.branch("council", first, &who(2)).unwrap();
    commit(&mut s, "council", &[], 3);
    let deleted = s.delete_branch("council", &who(4)).unwrap();
    // Another branch used the name meanwhile.
    s.branch("council", first, &who(5)).unwrap();
    s.delete_branch("council", &who(6)).unwrap();
    s.undo(deleted, &who(7)).unwrap();
    s.rename_branch("council", "mandate", &who(8)).unwrap();
    let m = check(&s);
    assert_eq!(drawn(&m)[1..], pairs(&[("3", "mandate")]));
    assert!(m.lines[1].live);
}

#[test]
fn deleted_branches_keep_separate_lines() {
    let mut s = start();
    let first = s.branches().unwrap()["main"];
    s.branch("council", first, &who(2)).unwrap();
    let a = commit(&mut s, "council", &[], 3);
    s.branch("idea", a, &who(4)).unwrap();
    let b = commit(&mut s, "idea", &[], 5);
    s.tag("kept", b, &who(6)).unwrap();
    s.delete_branch("council", &who(7)).unwrap();
    s.delete_branch("idea", &who(8)).unwrap();
    let expected = [("3", "council"), ("5", "idea")];
    assert_eq!(drawn(&check(&s))[1..], pairs(&expected));
}

#[test]
fn a_track_is_used_again_once_it_is_free() {
    let mut s = start();
    let first = s.branches().unwrap()["main"];
    commit(&mut s, "main", &[], 2);
    s.branch("council", first, &who(3)).unwrap();
    commit(&mut s, "council", &[], 4);
    let next = commit(&mut s, "main", &[], 5);
    commit(&mut s, "main", &[], 6);
    s.branch("idea", next, &who(7)).unwrap();
    commit(&mut s, "idea", &[], 8);
    let tracks: Vec<_> = check(&s).links.iter().map(|l| l.track).collect();
    assert_eq!(tracks, [1, 1]);
}

#[test]
fn generated_histories_are_drawn_exactly() {
    let mut merges = 0;
    let mut beside = 0;
    for seed in 1..=60u32 {
        let mut n = seed.wrapping_mul(7_919);
        let mut dice = |max: usize| {
            n = n.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (n >> 8) as usize % max
        };
        let mut s = start();
        let mut made = vec![s.branches().unwrap()["main"]];
        let mut steps = Vec::new();
        for time in 102..170 {
            let names: Vec<_> = s.branches().unwrap().into_keys().collect();
            let branch = names[dice(names.len())].clone();
            let at = made[dice(made.len())];
            let name = format!("b{}", dice(9));
            // Refused steps are part of the exercise.
            let step = match dice(12) {
                0..=4 => {
                    // Clocks differ between computers.
                    made.push(commit(&mut s, &branch, &[], time - dice(4) as i64));
                    continue;
                }
                5 | 6 => {
                    let taken: Vec<_> = (0..1 + dice(3)).map(|_| made[dice(made.len())]).collect();
                    write(&mut s, &branch);
                    if let Ok(next) = s.candidate(&branch, &taken) {
                        let id = s.commit(&next, &who(time), &who(time), "m\n");
                        made.extend(id);
                    }
                    continue;
                }
                7 | 8 => s.branch(&name, at, &who(time)),
                9 => s.delete_branch(&branch, &who(time)),
                10 => s.rename_branch(&branch, &name, &who(time)),
                _ if dice(3) == 0 => s.tag(&name, at, &who(time)),
                _ => match steps.is_empty() {
                    true => continue,
                    false => s.undo(steps[dice(steps.len())], &who(time)),
                },
            };
            steps.extend(step);
            check(&s);
        }
        let m = check(&s);
        merges += m.links.iter().filter(|l| !l.start).count();
        beside += m.links.iter().filter(|l| l.track > 1).count();
    }
    assert!(
        merges > 100 && beside > 50,
        "{merges} merges, {beside} beside"
    );
}
