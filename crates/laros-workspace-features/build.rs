//! Empty. With it, Cargo reads the `build-dependencies` in `Cargo.toml`.
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
}
