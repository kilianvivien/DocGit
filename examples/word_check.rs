//! Exercise private files locally. Print only counts and error categories, never text or paths.
use docgit_core::{
    formats::docx,
    project::{Project, code},
    store::Memory,
};
use serde_json::{Value, json};

fn check(file: &[u8]) -> Result<Value, &'static str> {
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
                let copy = docx::read(&bytes).map_err(|_| "reopen")?;
                json!({"same_lines":input.lines==copy.lines,"same_page":input.page==copy.page,"comments":copy.remarks.len(),"tracked":copy.rejected.is_some()})
            }
            Err(e) => json!({"error":code(&e)}),
        };
        result[if comments { "with_comments" } else { "clean" }] = status;
    }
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
        let mut request = first.clone();
        request["branch"] = json!("main");
        request["format"] = json!("docx");
        for tracked in [false, true] {
            if tracked {
                request["since"] = before.clone()
            }
            let status = project
                .export(&request)
                .ok()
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
    for (i, path) in std::env::args_os().skip(1).enumerate() {
        let result = std::fs::read(path)
            .map_err(|_| "file")
            .and_then(|bytes| check(&bytes))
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
