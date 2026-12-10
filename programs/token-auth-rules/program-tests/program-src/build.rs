//! Prepares the program's `src/utils.rs` for `src/lib.rs` (see there).
//!
//! The file is compiled as-is except for one call: `AccountInfo::realloc`
//! (solana-account-info 1.x/2.x) is `AccountInfo::resize` in 3.x. The function
//! that makes it (`resize_or_reallocate_account_raw`) runs only on-chain; the
//! tests never call it.
use std::{env, fs, path::PathBuf};

fn main() {
    let src = PathBuf::from("../../src/utils.rs");
    println!("cargo:rerun-if-changed={}", src.display());

    let code = fs::read_to_string(&src).expect("read ../../src/utils.rs");
    let from = ".realloc(new_size, false)";
    assert_eq!(
        code.matches(from).count(),
        1,
        "../../src/utils.rs changed: update program-tests/program-src/build.rs"
    );
    let code = code
        .replace(from, ".resize(new_size)")
        // `include!` does not take inner doc comments.
        .replace("//!", "//");

    let out = PathBuf::from(env::var("OUT_DIR").unwrap()).join("utils.rs");
    fs::write(out, code).expect("write utils.rs");
}
