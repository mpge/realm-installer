//! Track migrations embedded in the server binary.
fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
}
