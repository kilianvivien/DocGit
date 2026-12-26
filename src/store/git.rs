//! A bare SHA-256 repository. Follow only published heads and tags. In particular,
//! never enumerate all objects (which would disclose deleted branches and receipts).
use super::*;
use std::io::{Cursor, Write};
use zip::{ZipWriter, write::SimpleFileOptions};

impl<B: Backend> Store<B> {
    pub fn git_archive(&self, branch: &str) -> Result<Vec<u8>> {
        let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
        let failed = |_| Error::Storage("Git archive".into());
        let mut write = |name: &str, data: &[u8]| -> Result<()> {
            archive
                .start_file(format!("project.git/{name}"), SimpleFileOptions::default())
                .map_err(failed)?;
            archive.write_all(data).map_err(|_| Error::TooLarge)
        };
        let mut refs = BTreeMap::new();
        for (prefix, points) in [(HEADS, self.branches()?), (TAGS, self.tags()?)] {
            for (name, id) in points {
                let path = format!("{prefix}{name}");
                check_reference(&path, &refs)?;
                write(&path, format!("{id}\n").as_bytes())?;
                refs.insert(path, id);
            }
        }
        let head = head_name(branch);
        if !refs.contains_key(&head) {
            return Err(Error::Unknown(branch.into()));
        }
        write("HEAD", format!("ref: {head}\n").as_bytes())?;
        write("config",b"[core]\nrepositoryformatversion = 1\nbare = true\n[extensions]\nobjectformat = sha256\n")?;
        visit(&self.backend, refs.into_values(), |id, packed| {
            let hex = id.to_string();
            write(
                &format!("objects/{}/{}", &hex[..2], &hex[2..]),
                &packed.data,
            )?;
            Ok(())
        })?;
        Ok(archive.finish().map_err(failed)?.into_inner())
    }
}

pub(super) fn visit(
    b: &impl Backend,
    roots: impl Iterator<Item = Id>,
    mut each: impl FnMut(Id, &Packed) -> Result<()>,
) -> Result<()> {
    let mut pending: Vec<_> = roots.map(|id| (id, Kind::Commit)).collect();
    let mut seen = BTreeMap::new();
    while let Some((id, kind)) = pending.pop() {
        if let Some(previous) = seen.insert(id, kind) {
            if previous != kind {
                return Err(Error::Damaged(id));
            }
            continue;
        }
        let packed = b.object(id)?.ok_or(Error::Missing(id))?;
        let body = unpack(id, kind, &packed)?;
        match kind {
            Kind::Commit => {
                let commit = Commit::read(id, &body)?;
                pending.push((commit.tree, Kind::Tree));
                pending.extend(commit.parents.into_iter().map(|id| (id, Kind::Commit)));
            }
            Kind::Tree => {
                for entry in read_tree(id, &body)? {
                    pending.push((entry.id, if entry.folder { Kind::Tree } else { Kind::Blob }));
                }
            }
            Kind::Blob => {}
        }
        each(id, &packed)?;
    }
    Ok(())
}
