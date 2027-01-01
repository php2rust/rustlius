//! Makes the tests again when the recorded files change.

fn main() {
    println!("cargo:rerun-if-changed=tests/recorded");
}
