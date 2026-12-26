//! Static reports. Only escaped text crosses the boundary into HTML.
use crate::{
    comments,
    document::{Document, Style, changes, leaves},
    points,
    store::{Backend, Error, Files, Id, Result, Signature, Store},
};
use std::collections::{BTreeMap, HashMap};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// `2026-12-26 12:10`, which reads the same in both languages.
fn day(local: String) -> String {
    local.replace('T', " ").chars().take(16).collect()
}

/// What a person calls a version: its message, who wrote it and when.
fn named<B: Backend>(store: &Store<B>, id: Id) -> Result<String> {
    let commit = store.commit_at(id)?;
    let message = commit.message.lines().next().unwrap_or_default();
    let date = day(commit.author.local());
    let id = id.to_string();
    let name = escape(&commit.author.name);
    Ok(format!(
        "{} · {name} · {date} · {}",
        escape(message),
        &id[..8]
    ))
}

/// The title each passage stands under.
fn titles(doc: &Document) -> HashMap<&str, String> {
    let mut title = String::new();
    let mut out = HashMap::new();
    for block in &doc.blocks {
        if matches!(block.style, Style::Heading { .. }) {
            title = block.text.clone();
        }
        out.insert(block.id.as_str(), title.clone());
        for inner in block.rows.iter().flatten() {
            out.insert(inner.id.as_str(), title.clone());
        }
    }
    out
}

/// What was said about this version, in the order it was said.
fn discussions(files: &Files, doc: &Document, fr: bool) -> Result<String> {
    let tr = |en: &'static str, french: &'static str| if fr { french } else { en };
    let mut html = format!("<section><h2>{}</h2>", tr("Comments", "Commentaires"));
    let all = comments::list(files, doc)?;
    if all.is_empty() {
        html += tr("<p>None</p>", "<p>Aucun</p>");
    }
    for thread in all {
        let state = match thread["state"].as_str() {
            Some("resolved") => tr("Resolved", "Réglé"),
            Some("accepted") => tr("Accepted", "Accepté"),
            Some("rejected") => tr("Rejected", "Refusé"),
            _ => tr("Open", "Ouvert"),
        };
        let about = thread["quote"].as_str().unwrap_or_default();
        let about = match comments::pictured(about) {
            true => tr("Image", "Image"),
            false => about,
        };
        html += &format!("<h3>{state}</h3><blockquote>{}</blockquote>", escape(about));
        if let Some(words) = thread["instead"].as_str() {
            let words = escape(words);
            html += &format!("<p>{} <ins>{words}</ins></p>", tr("Proposed:", "Proposé :"));
        }
        for event in thread["events"].as_array().into_iter().flatten() {
            let text = event["text"].as_str().unwrap_or_default();
            if text.is_empty() {
                continue;
            }
            let who = Signature {
                name: event["who"].as_str().unwrap_or_default().to_owned(),
                time: event["time"].as_i64().unwrap_or_default(),
                offset: event["offset"].as_i64().unwrap_or_default() as i16,
            };
            html += &format!(
                "<p><b>{}</b> · {}<br>{}</p>",
                escape(&who.name),
                day(who.local()),
                escape(text)
            );
        }
    }
    Ok(html + "</section>")
}

pub(crate) fn report<B: Backend>(
    store: &Store<B>,
    head: Id,
    kind: &str,
    from: Option<Id>,
    talk: bool,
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
    // Somebody who gets the file must see at once whether it is all there is.
    html += &format!(
        "<p>{}</p>",
        match talk {
            true => tr(
                "Complete report, with the comments of the version.",
                "Rapport complet, avec les commentaires de la version."
            ),
            false => tr(
                "Comments are left out of this report.",
                "Les commentaires ne sont pas dans ce rapport."
            ),
        }
    );
    if kind == "comparison" {
        let id = from.ok_or(Error::Unsupported)?;
        let old = Document::read(&store.files(id)?)?;
        let delta = changes(Some(&old), &doc);
        html += &format!(
            "<p><b>{}</b> {}<br><b>{}</b> {}</p><p>{} {}</p>",
            tr("From", "De"),
            named(store, id)?,
            tr("To", "À"),
            named(store, head)?,
            delta.len(),
            match delta.len() {
                1 => tr("passage changed", "passage modifié"),
                _ => tr("passages changed", "passages modifiés"),
            }
        );
        if old.page != doc.page {
            html += tr("<p>Page setup changed</p>", "<p>Mise en page modifiée</p>")
        }
        let titles = [titles(&doc), titles(&old)];
        for c in delta {
            let details = c.json();
            // A passage that is gone stands under the title it had.
            let title = titles.iter().find_map(|t| t.get(c.id.as_str()));
            let title = title.filter(|t| !t.is_empty());
            let title = title.map_or(tr("Beginning", "Début"), String::as_str);
            let only = |kind| c.runs.iter().all(|(k, _)| *k == kind) && !c.runs.is_empty();
            let what = match () {
                _ if only("ins") => tr(" · Added", " · Ajout"),
                _ if only("del") => tr(" · Deleted", " · Suppression"),
                _ => "",
            };
            html += &format!("<section><h2>{}{what}</h2>", escape(title));
            if let Some([[rows, columns], now]) = c.size {
                html += &format!(
                    "<p>{} {rows} × {columns} → {} × {}</p>",
                    tr("Table, rows × columns:", "Tableau, lignes × colonnes :"),
                    now[0],
                    now[1]
                );
            }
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
        html += &format!("<p>Version {}</p>", named(store, head)?);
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
                    let id = id.to_string();
                    html += &format!("<p>{} · {}</p>", escape(name), &id[..8])
                } else {
                    html += tr("<p>Unknown</p>", "<p>Inconnu</p>")
                }
                html += "</section>"
            }
        }
    }
    if talk {
        html += &discussions(&store.files(head)?, &doc, fr)?;
    }
    Ok((html + "</main></html>").into_bytes())
}
