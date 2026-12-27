//! What the reader makes of a file: `cargo run -p docgit-reader --example show -- file`.
fn main() {
    let path = std::env::args().nth(1).expect("a file");
    let file = std::fs::read(&path).expect("a file that can be read");
    println!("{}", docgit_reader::read(&path, &file));
}
