use std::{env, path::PathBuf};
use std::path::Path;

fn main() {
  tauri_build::build();
  // DOC：https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-flags
  println!("cargo:rustc-link-search=native={}", "./src-c/static-lib");
  // 静态库创建
  println!("cargo:rustc-link-lib=static={}", "hello");
	// let library_name = "hellowrold";
	// let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
	// println!("cargo:rustc-link-lib=static={}", library_name);
	// println!("cargo:rustc-link-search=native={}", Path::new(&root).join("../").display());
}
