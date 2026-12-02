//! JNI entry point used by miniquad's Android MainActivity.
//!
//! The Java side loads `libstarfall_evolution.so` and calls `quad_main()`
//! from a native thread. `cargo rustc --crate-type cdylib` compiles this
//! together with the normal macroquad `main`.

#[allow(clippy::main_recursion)] // JNI entrypoint calls macroquad's generated main once.
#[no_mangle]
pub extern "C" fn quad_main() {
    super::main();
}
