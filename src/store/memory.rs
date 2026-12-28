//! A project that lives in memory, for tests.
use super::{Backend, Edits, Error, Id, Move, Operation, Packed, Result};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default)]
struct State {
    objects: BTreeMap<Id, Packed>,
    references: BTreeMap<String, Id>,
    operations: Vec<Operation>,
    working: BTreeMap<String, Edits>,
    note: Option<Vec<u8>>,
}

#[derive(Debug, Default)]
pub struct Memory {
    now: State,
    before: Option<State>,
}

impl Backend for Memory {
    fn writable(&self) -> bool {
        true
    }
    fn begin(&mut self) -> Result<()> {
        if self.before.is_some() {
            return Err(Error::Storage("a transaction is already open".into()));
        }
        self.before = Some(self.now.clone());
        Ok(())
    }
    fn commit(&mut self) -> Result<()> {
        self.before = None;
        Ok(())
    }
    fn rollback(&mut self) {
        if let Some(before) = self.before.take() {
            self.now = before;
        }
    }
    fn object(&self, id: Id) -> Result<Option<Packed>> {
        Ok(self.now.objects.get(&id).cloned())
    }
    fn object_ids(&self) -> Result<Vec<Id>> {
        Ok(self.now.objects.keys().copied().collect())
    }
    fn add_object(&mut self, id: Id, object: &Packed) -> Result<()> {
        self.now.objects.entry(id).or_insert_with(|| object.clone());
        Ok(())
    }
    fn references(&self) -> Result<BTreeMap<String, Id>> {
        Ok(self.now.references.clone())
    }
    fn set_reference(&mut self, name: &str, target: Option<Id>) -> Result<()> {
        match target {
            Some(id) => self.now.references.insert(name.to_owned(), id),
            None => self.now.references.remove(name),
        };
        Ok(())
    }
    fn operations(&self) -> Result<Vec<Operation>> {
        Ok(self.now.operations.clone())
    }
    fn add_operation(&mut self, time: &str, kind: &str, who: &str) -> Result<i64> {
        let id = self.now.operations.len() as i64 + 1;
        self.now.operations.push(Operation {
            id,
            time: time.to_owned(),
            kind: kind.to_owned(),
            who: who.to_owned(),
            moves: Vec::new(),
        });
        Ok(id)
    }
    fn add_move(&mut self, operation: i64, change: &Move) -> Result<()> {
        let index = operation as usize - 1;
        self.now.operations[index].moves.push(change.clone());
        Ok(())
    }
    fn working(&self, branch: &str) -> Result<Edits> {
        Ok(self.now.working.get(branch).cloned().unwrap_or_default())
    }
    fn set_working(&mut self, branch: &str, path: &str, edit: Option<&super::Edit>) -> Result<()> {
        let edits = self.now.working.entry(branch.to_owned()).or_default();
        match edit {
            Some(edit) => edits.insert(path.to_owned(), edit.clone()),
            None => edits.remove(path),
        };
        Ok(())
    }
    fn rename_working(&mut self, from: &str, to: &str) -> Result<()> {
        if let Some(edits) = self.now.working.remove(from) {
            self.now.working.insert(to.to_owned(), edits);
        }
        Ok(())
    }
    fn note(&self) -> Result<Option<Vec<u8>>> {
        Ok(self.now.note.clone())
    }
    fn set_note(&mut self, note: Option<&[u8]>) -> Result<()> {
        self.now.note = note.map(<[u8]>::to_vec);
        Ok(())
    }
}
