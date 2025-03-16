fn main() {
  tauri_build::build();
  // DOC：https://doc.rust-lang.org/cargo/reference/build-scripts.html#rustc-flags
  println!("cargo:rustc-link-search=native={}", "./libhelloworld.a");
  // 静态库创建
  println!("cargo:rustc-link-lib=static={}", "hellowrold");

  // 指定库路径
  // println!("cargo:rustc-flags=-L /root/p/pphome/_submodule/light/src-tauri/libhelloworld.a");

  // 指定库名称
  // println!("cargo:rustc-flags=-l {}", "hellowrold");
  // println!("cargo::rustc-flags=./libhellowrold.so")
}
