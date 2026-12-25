//! The history as a railway map: which line each commit is on, and where lines leave and join.
//! Git does not record the branch a commit was made on. The operation log does.
use crate::store::{Backend, Commit, Id, Result, Store};
use std::collections::{BTreeMap, BTreeSet, HashMap};

pub struct Line {
    pub name: String,
    /// The branch still exists. Several lines can carry the name of a deleted branch.
    pub live: bool,
}

pub struct Station {
    pub id: Id,
    pub commit: Commit,
    pub line: usize,
}

/// A parent on another line. On the same line, the parent is the station before.
#[derive(Debug, PartialEq, Eq)]
pub struct Link {
    pub from: usize,
    pub to: usize,
    /// The line starts here. Otherwise it is a merge.
    pub start: bool,
    /// 0 when the link leaves at the end of the rail. Otherwise the parent's line has moved on,
    /// and the link runs beside it on this track, from the exact station it left.
    pub track: usize,
}

pub struct Map {
    pub lines: Vec<Line>,
    /// In time order. A parent always comes before its children.
    pub stations: Vec<Station>,
    pub links: Vec<Link>,
}

const HEADS: &str = "refs/heads/";

/// The branch, under its latest name, on which each commit was made.
fn made_on<B: Backend>(store: &Store<B>) -> Result<HashMap<Id, String>> {
    // Each branch has a number, because names change and are used again.
    let mut names: Vec<String> = Vec::new();
    let mut now: HashMap<String, usize> = HashMap::new();
    let mut gone: Vec<(String, Id, usize)> = Vec::new();
    let mut made: HashMap<Id, usize> = HashMap::new();
    for operation in store.operations()? {
        let moves: Vec<_> = (operation.moves.iter())
            .filter_map(|m| Some((m.name.strip_prefix(HEADS)?, m.before, m.after)))
            .collect();
        let mut left = Vec::new();
        for (name, before, _) in moves.iter().filter(|m| m.2.is_none()) {
            if let (Some(branch), Some(id)) = (now.remove(*name), before) {
                left.push((name.to_string(), *id, branch));
            }
        }
        for (name, before, after) in &moves {
            let Some(after) = after else { continue };
            if before.is_none() {
                let renamed = (left.len() == 1).then(|| left.pop().unwrap().2);
                let back = || {
                    let same = |g: &(String, Id, usize)| g.0 == *name && g.1 == *after;
                    let i = gone.iter().rposition(same)?;
                    (operation.kind == "undo").then(|| gone.remove(i).2)
                };
                let branch = renamed.or_else(back).unwrap_or_else(|| {
                    names.push(String::new());
                    names.len() - 1
                });
                names[branch] = name.to_string();
                now.insert(name.to_string(), branch);
            }
            if let Some(branch) = now.get(*name) {
                made.entry(*after).or_insert(*branch);
            }
        }
        gone.extend(left);
    }
    Ok((made.into_iter())
        .map(|(id, branch)| (id, names[branch].clone()))
        .collect())
}

pub fn map<B: Backend>(store: &Store<B>) -> Result<Map> {
    let heads = store.branches()?;
    let roots: Vec<_> = heads
        .values()
        .chain(store.tags()?.values())
        .copied()
        .collect();
    let mut history = store.history(&roots)?;
    history.reverse();
    let at: HashMap<Id, usize> = (history.iter().enumerate())
        .map(|(i, c)| (c.0, i))
        .collect();
    let parent = |i: usize| history[i].1.parents.first().map(|id| at[id]);
    let made = made_on(store)?;
    let made = |i: usize| made.get(&history[i].0).map(String::as_str);

    // A line is always an unbroken run of first parents, so its rail never claims a false origin.
    let mut lines: Vec<Line> = Vec::new();
    let mut line: Vec<Option<usize>> = vec![None; history.len()];
    let mut names: Vec<_> = heads.keys().collect();
    names.sort_by_key(|name| *name != "main");
    for name in names {
        let mut i = Some(at[&heads[name]]);
        while i.is_some_and(|i| made(i) != Some(name)) {
            i = parent(i.unwrap());
        }
        while let Some(own) = i.filter(|&i| made(i) == Some(name) && line[i].is_none()) {
            line[own] = Some(lines.len());
            i = parent(own);
        }
        lines.push(Line {
            name: name.clone(),
            live: true,
        });
    }
    // Commits of a deleted branch, or of one that has moved back, that something still needs.
    for last in (0..history.len()).rev() {
        if line[last].is_some() {
            continue;
        }
        let name = made(last);
        let mut i = Some(last);
        while let Some(own) = i.filter(|&i| line[i].is_none() && made(i) == name) {
            line[own] = Some(lines.len());
            i = parent(own);
        }
        lines.push(Line {
            name: name.unwrap_or_default().to_owned(),
            live: false,
        });
    }

    // `main` first, then in the order in which the lines start. Empty branches come last.
    let first = |l: usize| {
        line.iter()
            .position(|x| *x == Some(l))
            .unwrap_or(usize::MAX)
    };
    let mut order: Vec<_> = (0..lines.len()).collect();
    order.sort_by_key(|&l| (!(lines[l].live && lines[l].name == "main"), first(l), l));
    let mut place = vec![0; lines.len()];
    for (row, l) in order.iter().enumerate() {
        place[*l] = row;
    }
    let mut sorted: Vec<_> = lines.into_iter().enumerate().collect();
    sorted.sort_by_key(|(l, _)| place[*l]);
    let lines: Vec<_> = sorted.into_iter().map(|(_, line)| line).collect();
    let row: Vec<_> = line.iter().map(|l| place[l.unwrap()]).collect();

    let mut links = Vec::new();
    // For each line, the tracks beside it: where the last link on each one turned off.
    let mut beside: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (to, (_, commit)) in history.iter().enumerate() {
        let mut seen = BTreeSet::new();
        for (n, id) in commit.parents.iter().enumerate() {
            let from = at[id];
            if (n == 0 && row[from] == row[to]) || !seen.insert(from) {
                continue;
            }
            let moved_on = (from + 1..to).any(|i| row[i] == row[from]);
            let track = if moved_on {
                let tracks = beside.entry(row[from]).or_default();
                let free = tracks.iter().position(|end| *end < from);
                let track = free.unwrap_or(tracks.len());
                tracks.resize(tracks.len().max(track + 1), 0);
                tracks[track] = to;
                track + 1
            } else {
                0
            };
            links.push(Link {
                from,
                to,
                start: n == 0,
                track,
            });
        }
    }
    let stations = (history.into_iter().zip(row))
        .map(|((id, commit), line)| Station { id, commit, line })
        .collect();
    Ok(Map {
        lines,
        stations,
        links,
    })
}
