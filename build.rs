fn main() {
  println!("cargo:rerun-if-changed=build.rs");
  // shuck's parser reports an error once its recursion uses 1.5 MiB of stack (its
  // `PARSER_STACK_BUDGET`), and the formatter's walk of the tree uses more on top of
  // that (about 1.8 MiB at most in testing). In the 1 MiB stack Rust gives a Wasm
  // module, nesting ran out of stack first (ex. 45 `$(if ...; fi)`, 46 `$(case ...)`,
  // 47 `$( (...) )`, 65 here-strings or 70 `$(...)`), which traps and stops the whole
  // `dprint fmt` run. tidy and dlang link with 8 MiB, but shuck's budget needs less,
  // and each dprint thread has an instance whose whole stack is committed memory, so
  // this is 4 MiB
  if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
    println!("cargo:rustc-link-arg-cdylib=-zstack-size=4194304");
  }
}
