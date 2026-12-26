//! Static reports. Only escaped text crosses the boundary into HTML.
use crate::{
    document::{Document, changes, leaves},
    points,
    store::{Backend, Error, Id, Result, Store},
};
use std::collections::BTreeMap;

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub(crate) fn report<B: Backend>(
    store: &Store<B>,
    head: Id,
    kind: &str,
    from: Option<Id>,
    fr: bool,
) -> Result<Vec<u8>> {
    let tr = |en: &'static str, french: &'static str| if fr { french } else { en };
    let label = match kind {
        "session" => "Session",
        "comparison" => tr("Comparison", "Comparaison"),
        "sources" => "Sources",
        _ => return Err(Error::Unsupported),
    };
    let doc = Document::read(&store.files(head)?)?;
    let title = format!("{label} · {}", escape(&doc.title));
    let language = tr("en", "fr");
    let mut html = format!(
        r#"<!doctype html><html lang="{language}"><meta charset="utf-8"><meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'"><title>{title}</title><style>body{{font:1rem/1.5 system-ui;max-width:48rem;margin:3rem auto;padding:1rem;overflow-wrap:anywhere}}p{{white-space:pre-wrap}}section{{border-top:1px solid;break-inside:avoid}}del{{background:#ffe5e5}}ins{{background:#dfffea}}</style><main><h1>{title}</h1>"#
    );
    html += &format!(
        "<p>{}</p>",
        tr(
            "This report may reveal deleted text.",
            "Ce rapport peut révéler du texte supprimé."
        )
    );
    if kind == "comparison" {
        let id = from.ok_or(Error::Unsupported)?;
        let old = Document::read(&store.files(id)?)?;
        let delta = changes(Some(&old), &doc);
        html += &format!(
            "<p>{} {id}<br>{} {head}</p><p>{} {}</p>",
            tr("From", "De"),
            tr("To", "À"),
            delta.len(),
            tr("passage changes", "modifications de passages")
        );
        if old.page != doc.page {
            html += tr("<p>Page setup changed</p>", "<p>Mise en page modifiée</p>")
        }
        for c in delta {
            let details = c.json();
            html += &format!("<section><h2>{}</h2>", escape(&c.id));
            if c.moved {
                html += tr("<p>Moved</p>", "<p>Déplacement</p>")
            }
            if !details["was"].is_null() || !details["marks"].is_null() {
                html += tr("<p>Formatting changed</p>", "<p>Style modifié</p>")
            }
            html += "<p>";
            for (kind, text) in c.runs {
                let words = escape(&text);
                match kind {
                    "ins" | "del" => html += &format!("<{kind}>{words}</{kind}>"),
                    _ => html += &words,
                }
            }
            html += "</p></section>";
        }
    } else {
        html += &format!("<p>Version {head}</p>");
        let panel = points::list(store, head)?;
        if kind == "session" {
            for p in panel["points"].as_array().ok_or(Error::Unsupported)? {
                let decision = &p["decision"];
                let state = match decision["state"].as_str() {
                    Some("approved") => tr("Approved", "Approuvé"),
                    Some("agreed") => tr("Provisionally agreed", "Accord provisoire"),
                    Some("parked") => tr("Parked", "Reporté"),
                    Some("proposed") => tr("Proposed", "Proposé"),
                    _ => tr("Open", "Ouvert"),
                };
                html += &format!(
                    "<section><h2>{} · {state}</h2>",
                    escape(p["number"].as_str().unwrap_or(""))
                );
                if p["conflicts"].as_array().is_some_and(|c| !c.is_empty()) {
                    html += tr("<strong>Conflict</strong>", "<strong>Conflit</strong>")
                }
                for option in p["options"].as_array().ok_or(Error::Unsupported)? {
                    html += &format!(
                        "<p><b>{}</b> {}</p>",
                        escape(option["source"].as_str().unwrap_or("")),
                        escape(option["value"]["text"].as_str().unwrap_or(""))
                    );
                }
                html += &format!(
                    "<p>{}</p></section>",
                    escape(decision["value"]["text"].as_str().unwrap_or(""))
                );
            }
        } else {
            // Walk the first-parent chain once for all passages. Do not mix
            // unrelated branches into the provenance of the committed text.
            let mut origins = BTreeMap::new();
            let mut current = head;
            let mut now = Document::read(&store.files(head)?)?;
            loop {
                let commit = store.commit_at(current)?;
                let parent = commit.parents.first().copied();
                let old = parent
                    .map(|id| Document::read(&store.files(id)?))
                    .transpose()?;
                for change in changes(old.as_ref(), &now) {
                    origins
                        .entry(change.id)
                        .or_insert((current, commit.author.name.clone()));
                }
                let Some(before) = old else { break };
                now = before;
                current = parent.unwrap();
            }
            html += tr(
                "<p>Last change on this branch for each passage</p>",
                "<p>Dernière modification de chaque passage sur cette branche</p>",
            );
            for b in leaves(&doc.blocks) {
                html += &format!("<section><p>{}</p>", escape(&b.bare()));
                if let Some((id, name)) = origins.get(&b.id) {
                    html += &format!("<p>{} · {id}</p>", escape(name))
                } else {
                    html += tr("<p>Unknown</p>", "<p>Inconnu</p>")
                }
                html += "</section>"
            }
        }
    }
    Ok((html + "</main></html>").into_bytes())
}
