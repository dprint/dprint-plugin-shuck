fn main() {
  // shuck's parser reports an error past 100 levels of nesting, but about 70 nested
  // command substitutions already ran out of the 1 MiB stack Rust gives a Wasm module,
  // which traps and stops the whole `dprint fmt` run
  if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
    println!("cargo:rustc-link-arg-cdylib=-zstack-size=8388608");
  }
}
