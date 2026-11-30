// The built-in recipes and tools are compiled in (include_dir); rebuild when they change.
fn main() {
    println!("cargo:rerun-if-changed=../../recipes");
    println!("cargo:rerun-if-changed=../../tools");
}
