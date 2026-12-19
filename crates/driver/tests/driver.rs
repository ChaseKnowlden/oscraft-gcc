use std::process::Command;

#[test]
fn reports_compiler_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_oscraft-gcc"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert_eq!(
        output.stdout,
        concat!("oscraft-gcc ", env!("CARGO_PKG_VERSION"), "\n").as_bytes()
    );
    assert!(output.stderr.is_empty());
}

#[test]
fn unsupported_compilation_fails() {
    let output = Command::new(env!("CARGO_BIN_EXE_oscraft-gcc"))
        .args(["-c", "input.c"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(!output.stderr.is_empty());
}
