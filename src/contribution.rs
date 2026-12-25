//! A separate contribution adds blocks to an outline. It never replaces existing text.
use crate::{
    document::{Block, Document, Style, leaves},
    store::{Error, Result},
};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

fn passage(block: &Block) -> String {
    leaves([block])
        .map(Block::bare)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Insertion slots are numbered by the number of blocks before them.
/// A chapter ends at the next heading. The opening and end are always choices.
fn chapters(base: &Document) -> Vec<(usize, String)> {
    let mut result = vec![];
    let mut previous = None;
    for (index, block) in base.blocks.iter().enumerate() {
        if matches!(block.style, Style::Heading { .. }) {
            if let Some(title) = previous.take() {
                result.push((index, title))
            }
            previous = Some(block.bare());
        }
    }
    if let Some(title) = previous {
        result.push((base.blocks.len(), title))
    }
    result
}

fn words(text: &str) -> BTreeSet<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.chars().count() > 2)
        .map(str::to_lowercase)
        .collect()
}

pub fn outline(base: &Document, blocks: &[Block]) -> Value {
    let chapters = chapters(base);
    // Only words unique to one chapter can point to it.
    let mut index = BTreeMap::new();
    for (slot, title) in &chapters {
        for token in words(title) {
            index
                .entry(token)
                .and_modify(|v| *v = None)
                .or_insert(Some(*slot));
        }
    }
    let existing: BTreeSet<_> = base.blocks.iter().map(passage).collect();
    let mut context = None;
    let mut rows = vec![];
    for block in blocks {
        let text = passage(block);
        let mut scores = BTreeMap::new();
        for token in words(&text) {
            if let Some(Some(slot)) = index.get(&token) {
                *scores.entry(*slot).or_insert(0usize) += 1;
            }
        }
        let best = scores.values().max();
        let mut winners = scores.keys().filter(|k| scores.get(k) == best).copied();
        let matched = winners.next().filter(|_| winners.next().is_none());
        let heading = matches!(block.style, Style::Heading { .. });
        if heading {
            context = matched;
        }
        let duplicate = !text.trim().is_empty() && existing.contains(&text);
        rows.push(
            json!({"text":text,"heading":heading,"duplicate":duplicate,"slot":context.or(matched)}),
        );
    }
    json!({"chapters":chapters,"end":base.blocks.len(),"rows":rows})
}

/// Every passage has an explicit answer. Null leaves it in the as-received commit only.
pub fn placed(
    mut base: Document,
    received: &Document,
    answers: &Value,
    limit: usize,
) -> Result<Document> {
    let invalid = || Error::Unknown("placement".into());
    let answers = answers
        .as_array()
        .filter(|a| a.len() == received.blocks.len())
        .ok_or_else(invalid)?;
    let mut allowed: BTreeSet<_> = chapters(&base).into_iter().map(|(i, _)| i).collect();
    allowed.extend([0, base.blocks.len()]);
    let mut additions = BTreeMap::<usize, Vec<Block>>::new();
    for (block, answer) in received.blocks.iter().zip(answers) {
        if answer.is_null() {
            continue;
        }
        let slot = answer
            .as_u64()
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| allowed.contains(n))
            .ok_or_else(invalid)?;
        additions.entry(slot).or_default().push(block.clone());
    }
    if additions.is_empty() {
        return Err(Error::NothingToCommit);
    }
    let mut blocks = Vec::new();
    for (i, block) in std::mem::take(&mut base.blocks).into_iter().enumerate() {
        blocks.extend(additions.remove(&i).unwrap_or_default());
        blocks.push(block);
    }
    blocks.extend(additions.into_values().flatten());
    base.blocks = blocks;
    // Apply the editor's size and identity checks, including cells and notes.
    base.edited(&base.json(), limit)
}
