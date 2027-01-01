//! Exercise private files locally. Print only counts and error categories, never text or paths.
use docgit_core::{
    formats::docx,
    project::{Project, code},
    store::Memory,
};
use serde_json::{Value, json};

/// `save` is where the copies go, to open them in a word processor beside the originals: clean,
/// with comments, with one edit, and with that edit tracked.
fn check(file: &[u8], save: Option<&std::path::Path>) -> Result<Value, &'static str> {
    let keep = |kind: &str, bytes: &[u8]| match save {
        Some(stem) => {
            std::fs::write(format!("{}{kind}.docx", stem.display()), bytes).map_err(|_| "save")
        }
        None => Ok(()),
    };
    let input = docx::read(file).map_err(|_| "read")?;
    let first = json!({"title":"Test","file":"input.docx","message":"Start","who":"Tester","time":1767600000,"offset":0,"seed":"0".repeat(32)});
    let mut project =
        Project::from_document(Memory::default(), &first, file).map_err(|e| code(&e))?;
    let mut result = json!({"blocks":input.blocks.len(),"comments":input.remarks.len(),"tracked":input.rejected.is_some(),"warnings":input.found});
    for comments in [false, true] {
        let mut request = first.clone();
        request["branch"] = json!("main");
        request["format"] = json!("docx");
        request["comments"] = json!(comments);
        let status = match project.export(&request) {
            Ok(bytes) => {
                keep(if comments { "-comments" } else { "" }, &bytes)?;
                let copy = docx::read(&bytes).map_err(|_| "reopen")?;
                json!({"same_lines":input.lines==copy.lines,"same_page":input.page==copy.page,"comments":copy.remarks.len(),"tracked":copy.rejected.is_some()})
            }
            Err(e) => json!({"error":code(&e)}),
        };
        result[if comments { "with_comments" } else { "clean" }] = status;
    }
    let plan = |project: &mut Project<Memory>, since: &Value| {
        let kept = project.run(&json!({"do":"rehearse","branch":"main","since":since}));
        match kept["error"].is_string() {
            true => kept["error"].clone(),
            false => json!([kept["kept"], kept["shaped"], kept["made"], kept["lost"]]),
        }
    };
    // How many passages keep their XML, take the properties of the file, or are made anew.
    result["plan"] = plan(&mut project, &Value::Null);
    // Change a single ordinary passage and check the rest, including the
    // earlier text obtained by rejecting all changes in the review copy.
    let mut state = project.run(&json!({"do":"state","branch":"main"}));
    let before = state["history"][0]["id"].clone();
    let mut doc = state["doc"].take();
    let line = doc.as_array_mut().and_then(|blocks| {
        blocks
            .iter_mut()
            .find(|b| b["kind"] == "paragraph" && b["runs"].is_array())
    });
    if let Some(line) = line {
        let marker = "Roundtrip-test-7429 ";
        line["runs"]
            .as_array_mut()
            .unwrap()
            .insert(0, json!([marker]));
        for mut request in [
            json!({"do":"save","doc":doc}),
            json!({"do":"prepare"}),
            json!({"do":"commit","message":"One edit"}),
        ] {
            let action = request["do"].clone();
            for key in ["who", "time", "offset"] {
                request[key] = first[key].clone()
            }
            request["seed"] = json!("1".repeat(32));
            request["branch"] = json!("main");
            if project.run(&request)["error"].is_string() {
                result["edit_error"] = action;
                return Ok(result);
            }
        }
        result["edit_plan"] = plan(&mut project, &Value::Null);
        result["tracked_plan"] = plan(&mut project, &before);
        let mut request = first.clone();
        request["branch"] = json!("main");
        request["format"] = json!("docx");
        for tracked in [false, true] {
            if tracked {
                request["since"] = before.clone()
            }
            let copy = project.export(&request).ok();
            if let Some(bytes) = &copy {
                keep(if tracked { "-tracked" } else { "-edit" }, bytes)?;
            }
            let status = copy
                .and_then(|bytes| docx::read(&bytes).ok())
                .is_some_and(|copy| {
                    let mut lines = copy.lines;
                    let Some(line) = lines.iter_mut().find(|l| l.starts_with(marker)) else {
                        return false;
                    };
                    line.drain(..marker.len());
                    lines == input.lines
                        && if tracked {
                            copy.rejected.as_ref() == Some(&input.lines)
                        } else {
                            copy.rejected.is_none()
                        }
                });
            result[if tracked { "reject_edit" } else { "one_edit" }] = json!(status);
        }
    }
    Ok(result)
}
fn main() {
    std::panic::set_hook(Box::new(|_| eprintln!("File check interrupted")));
    let mut failed = false;
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    // The names are those of the order, so that they say nothing either.
    let folder = (args.first().is_some_and(|a| a == "--save") && args.len() > 1).then(|| {
        args.remove(0);
        std::path::PathBuf::from(args.remove(0))
    });
    for (i, path) in args.into_iter().enumerate() {
        let save = folder.as_ref().map(|f| f.join((i + 1).to_string()));
        let result = std::fs::read(path)
            .map_err(|_| "file")
            .and_then(|bytes| check(&bytes, save.as_deref()))
            .unwrap_or_else(|e| json!({"error":e}));
        failed |= result["clean"]["same_lines"] != true
            || result["clean"]["comments"] != 0
            || result["clean"]["tracked"] != false
            || result["with_comments"]["same_lines"] != true
            || result["edit_error"].is_string()
            || result["one_edit"] == false
            || result["reject_edit"] == false;
        println!("{} {result}", i + 1);
    }
    if failed {
        std::process::exit(1)
    }
}
