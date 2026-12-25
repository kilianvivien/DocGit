//! Read or create a project file, to check that files move between desktop and browser.
use docgit_core::{project::Project, store::Sqlite};
use serde_json::{Value, json};
use std::path::Path;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let path = Path::new(&args[0]);
    let mut project = match args.get(1) {
        Some(request) => {
            let request: Value = serde_json::from_str(request).expect("a JSON request");
            Project::create(Sqlite::create(path).unwrap(), &request).unwrap()
        }
        None => Project::open(Sqlite::open(path).unwrap()).unwrap(),
    };
    let verified = project.run(&json!({"do": "verify"}));
    println!(
        "{}",
        json!([project.run(&json!({"do": "state"})), verified])
    );
}
