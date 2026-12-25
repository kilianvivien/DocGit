//! Tests write plain text. The app sends blocks.
use docgit_core::{project::Project, store::Memory};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// The lines of a document, or of an answer that holds one.
#[allow(dead_code)]
pub fn text(answer: &Value) -> String {
    let blocks = answer["doc"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"));
    let lines: Vec<String> = blocks.iter().map(line).collect();
    lines.join("\n")
}
pub fn line(block: &Value) -> String {
    let runs = block["runs"].as_array().unwrap();
    runs.iter().filter_map(|run| run[0].as_str()).collect()
}
pub fn paragraph(id: &str, line: &str) -> Value {
    let runs = if line.is_empty() {
        json!([])
    } else {
        json!([[line]])
    };
    json!({"id": id, "kind": "paragraph", "runs": runs})
}
pub fn fresh() -> String {
    static COUNT: AtomicU64 = AtomicU64::new(1);
    format!("{:016x}", COUNT.fetch_add(1, Relaxed))
}
/// Save as someone who types would: equal lines keep their block, then lines in the same place.
#[allow(dead_code)]
pub fn write(p: &mut Project<Memory>, branch: &str, text: &str) -> Value {
    let state = p.run(&json!({"do": "state", "branch": branch}));
    let old = state["doc"].as_array().unwrap();
    let new: Vec<&str> = text.split('\n').collect();
    let mut left: Vec<_> = old
        .iter()
        .map(|b| (b["id"].as_str().unwrap(), line(b)))
        .collect();
    let same: Vec<Option<String>> = (new.iter())
        .map(|line| {
            let at = left.iter().position(|b| b.1 == *line)?;
            Some(left.remove(at).0.to_owned())
        })
        .collect();
    let doc: Vec<Value> = (new.iter().zip(same).enumerate())
        .map(|(i, (line, id))| match id {
            Some(id) => json!(id),
            None => {
                let here = old.get(i).and_then(|b| b["id"].as_str());
                let here = here.and_then(|id| left.iter().position(|b| b.0 == id));
                let id = here.map_or_else(fresh, |at| left.remove(at).0.to_owned());
                paragraph(&id, line)
            }
        })
        .collect();
    p.run(&json!({"do": "save", "branch": branch, "doc": doc}))
}
