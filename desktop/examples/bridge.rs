//! The desktop host behind standard input, for the browser tests. One JSON message a line, one
//! answer a line. The test plays the part of the window and its dialogs.
use docgit_desktop::{Desk, update::Source};
use serde_json::{Value, json};
use std::{io::BufRead, path::Path};

fn main() {
    let folder = std::env::args().nth(1).expect("a folder");
    // New versions come from the disk of the test, if it has some. Else there are none.
    let releases: Value = (std::env::var("DOCGIT_RELEASES").ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let text = |name: &str| releases[name].as_str().unwrap_or_default().to_owned();
    let source = Source {
        list: text("files") + "/list.json",
        files: text("files"),
        keys: releases["key"]
            .as_str()
            .map(String::from)
            .into_iter()
            .collect(),
        app: releases["app"].as_str().map(Into::into),
        package: false,
    };
    let mut desk = Desk::with_updates(Path::new(&folder), source).expect("a usable folder");
    for line in std::io::stdin().lock().lines() {
        let line: Value = serde_json::from_str(&line.unwrap()).unwrap();
        let window = line["window"].as_u64().unwrap_or(1);
        let answer = match line["do"].as_str() {
            Some("arrivals") => json!(desk.arrivals()),
            Some("leave") => {
                desk.leave(window);
                json!({})
            }
            _ => {
                let path = line["path"].as_str().map(str::as_bytes);
                desk.answer(window, line["message"].to_string().as_bytes(), path)
            }
        };
        println!("{answer}");
    }
}
