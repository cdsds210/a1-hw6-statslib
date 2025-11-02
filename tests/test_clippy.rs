/// Code quality tests using clippy and rustfmt
///
/// These tests ensure code follows Rust best practices and conventions.
/// Run locally with:
///   - cargo clippy -- -D warnings
///   - cargo fmt -- --check
///   - ./check_quality.sh (runs both)

#[test]
fn test_clippy_passes() {
    // This test runs clippy and fails if there are any warnings
    let output = std::process::Command::new("cargo")
        .args(["clippy", "--", "-D", "warnings"])
        .output()
        .expect("Failed to run cargo clippy");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        panic!(
            "Clippy found issues:\n\nSTDOUT:\n{}\n\nSTDERR:\n{}\n\nRun 'cargo clippy -- -D warnings' for details",
            stdout, stderr
        );
    }
}

#[test]
fn test_rustfmt_passes() {
    // This test checks if code is properly formatted
    let output = std::process::Command::new("cargo")
        .args(["fmt", "--", "--check"])
        .output()
        .expect("Failed to run cargo fmt");

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        panic!(
            "Code is not properly formatted:\n\nSTDOUT:\n{}\n\nSTDERR:\n{}\n\nRun 'cargo fmt' to fix formatting",
            stdout, stderr
        );
    }
}
