fn main() {
    // Since tauri-build 2.8 the Windows resource (with the Common Controls v6 application
    // manifest) is linked into every target, test binaries included, so integration tests
    // such as `tests/commands.rs` no longer need their own /MANIFESTDEPENDENCY link args.
    // Adding them again would embed a second manifest and fail with CVT1100.
    tauri_build::build();
}
