//! The engine's `storage.js`/`sapp-jsutils` (web storage, ticket 0207) and the
//! engine's `gamepad.js` (controllers, ticket 0219), in the web shell
//! `cargo shuyi web` packages (Shuyi Engine's `crates/cli/web/`, whose README says
//! why a game's binary sets this; ticket 1117), are miniquad JS plugins:
//! their `extern "C"` functions are implemented in JS and loaded into the
//! page at runtime, not linked in. Without `--allow-undefined`,
//! rust-lld treats them as link errors instead of leaving them as wasm
//! imports. Set here (via `cargo:rustc-link-arg`, additive) rather than in
//! `.cargo/config.toml`'s `rustflags`: a `RUSTFLAGS` env var (as CI sets,
//! for `-D warnings`) replaces config-file `rustflags` wholesale rather
//! than merging with it, which would silently drop this flag.
//!
//! The exe's icon and version info are the engine's: `cargo shuyi export
//! windows` links them in from `shuyi.ron`'s `app` part (engine#3049).

fn main() {
    // Only the target decides what this prints. Without this line cargo
    // runs the script again after any change in the package and then
    // compiles the library too, which would undo ticket 1540's gain.
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo:rustc-link-arg=--allow-undefined");
    }
}
