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
            || result["with_comments"]["same_lines"] != true;
        println!("{} {result}", i + 1);
    }
    if failed {
        std::process::exit(1)
    }
}
