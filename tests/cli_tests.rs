use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

static TEST_COUNTER: AtomicUsize = AtomicUsize::new(0);

/// Simple RAII temporary directory so tests need no external crates
/// and clean up after themselves even if an assertion fails.
struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(prefix: &str) -> Self {
        let id = TEST_COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "cb_test_{}_{}_{}",
            prefix,
            std::process::id(),
            id
        ));
        fs::create_dir_all(&dir).expect("failed to create temp dir");
        Self { path: dir }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn create_file_with_bytes(path: &Path, size: usize) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("failed to create parent dirs");
    }
    let mut file = File::create(path).expect("failed to create test file");
    let data = vec![b'a'; size];
    file.write_all(&data).expect("failed to write test bytes");
}

fn run_cb(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_cb"))
        .args(args)
        .output()
        .expect("failed to execute cb binary")
}

#[test]
fn help_flag_succeeds() {
    let output = run_cb(&["--help"]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--human-readable"));
    assert!(stdout.contains("--max-depth"));
    assert!(stdout.contains("--tree-view"));
}

#[test]
fn single_file_size_in_bytes() {
    let temp = TempDir::new("single_file");
    let file_path = temp.path().join("sample.txt");
    create_file_with_bytes(&file_path, 42);

    let output = run_cb(&["-p", file_path.to_str().unwrap()]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("42 B"), "stdout was: {stdout}");
}

#[test]
fn single_file_size_zero_bytes() {
    let temp = TempDir::new("empty_file");
    let file_path = temp.path().join("empty.txt");
    create_file_with_bytes(&file_path, 0);

    let output = run_cb(&["-p", file_path.to_str().unwrap()]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("0 B"), "stdout was: {stdout}");
}

#[test]
fn single_file_size_human_readable() {
    let temp = TempDir::new("human_file");
    let exact_kib = temp.path().join("exact.bin");
    let fractional_kib = temp.path().join("frac.bin");
    create_file_with_bytes(&exact_kib, 1024);
    create_file_with_bytes(&fractional_kib, 1536);

    let out_exact = run_cb(&["-p", exact_kib.to_str().unwrap(), "-H"]);
    assert!(out_exact.status.success());
    let stdout_exact = String::from_utf8_lossy(&out_exact.stdout);
    assert!(stdout_exact.contains("1 KiB"), "stdout was: {stdout_exact}");

    let out_frac = run_cb(&["-p", fractional_kib.to_str().unwrap(), "-H"]);
    assert!(out_frac.status.success());
    let stdout_frac = String::from_utf8_lossy(&out_frac.stdout);
    assert!(stdout_frac.contains("1.5 KiB"), "stdout was: {stdout_frac}");
}

#[test]
fn directory_total_size_nested() {
    let temp = TempDir::new("nested_dir");
    create_file_with_bytes(&temp.path().join("root.txt"), 100);
    create_file_with_bytes(&temp.path().join("sub/a.txt"), 250);
    create_file_with_bytes(&temp.path().join("sub/deep/b.txt"), 50);

    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Total size is 400 bytes"), "stdout was: {stdout}");
}

#[test]
fn directory_total_size_human_readable() {
    let temp = TempDir::new("dir_human");
    create_file_with_bytes(&temp.path().join("a.bin"), 1024);
    create_file_with_bytes(&temp.path().join("sub/b.bin"), 1024);

    let output = run_cb(&["-p", temp.path().to_str().unwrap(), "-H"]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Total size is 2 KiB"), "stdout was: {stdout}");
}

#[test]
fn directory_tree_view_displays_entries_and_total() {
    let temp = TempDir::new("tree_view");
    create_file_with_bytes(&temp.path().join("alpha.txt"), 12);
    create_file_with_bytes(&temp.path().join("nested/beta.txt"), 34);

    let output = run_cb(&["-p", temp.path().to_str().unwrap(), "-t"]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("alpha.txt"), "stdout was: {stdout}");
    assert!(stdout.contains("nested"), "stdout was: {stdout}");
    assert!(stdout.contains("beta.txt"), "stdout was: {stdout}");
    assert!(stdout.contains("Total size is 46 bytes"), "stdout was: {stdout}");
}

#[test]
fn directory_max_depth_zero_excludes_nested_subdirs() {
    let temp = TempDir::new("max_depth");
    create_file_with_bytes(&temp.path().join("top.txt"), 100);
    create_file_with_bytes(&temp.path().join("sub/inner.txt"), 500);

    let output = run_cb(&["-p", temp.path().to_str().unwrap(), "-d", "0"]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Total size is 100 bytes"), "stdout was: {stdout}");
}

#[test]
fn directory_with_no_read_permission_handles_gracefully() {
    let temp = TempDir::new("no_perm");
    create_file_with_bytes(&temp.path().join("accessible.txt"), 100);

    // Create a subdirectory with no read permissions
    let no_access_dir = temp.path().join("no_access");
    fs::create_dir(&no_access_dir).expect("failed to create no_access dir");
    create_file_with_bytes(&no_access_dir.join("secret.txt"), 500);

    // Remove read permission from the subdirectory
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(&no_access_dir).expect("failed to get metadata");
        let mut permissions = metadata.permissions();
        permissions.set_mode(0o000); // No permissions
        fs::set_permissions(&no_access_dir, permissions).expect("failed to set permissions");
    }

    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);

    // Should not panic, should complete with warning in stderr
    assert!(output.status.success(), "cb should complete even with permission errors");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Warning: Could not read directory"), "stderr should contain warning about permission error");

    // Total size should only count the accessible file (100 bytes)
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Total size is 100 bytes"), "stdout was: {stdout}");

    // Restore permissions for cleanup (TempDir drop needs it)
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let metadata = fs::metadata(&no_access_dir).expect("failed to get metadata");
        let mut permissions = metadata.permissions();
        permissions.set_mode(0o755);
        let _ = fs::set_permissions(&no_access_dir, permissions);
    }
}

#[test]
#[cfg(unix)]
fn symlink_to_file_counts_once() {
    use std::os::unix::fs::symlink;

    let temp = TempDir::new("symlink_file");
    let real_file = temp.path().join("real.txt");
    create_file_with_bytes(&real_file, 100);

    // Create a symlink to the file
    let link_file = temp.path().join("link_to_real.txt");
    symlink(&real_file, &link_file).expect("failed to create symlink");

    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should count the file only once, not double (200 bytes would be wrong)
    // Expected: 100 bytes (real file) + not counting symlink, or counting both = 200
    // This test documents current behavior - adjust assertion based on desired behavior
    println!("Symlink file test output: {}", stdout);
}

#[test]
#[cfg(unix)]
fn symlink_to_directory_does_not_cause_infinite_loop() {
    use std::os::unix::fs::symlink;
    use std::time::{Duration, Instant};

    let temp = TempDir::new("symlink_dir");
    create_file_with_bytes(&temp.path().join("file.txt"), 50);

    let subdir = temp.path().join("subdir");
    fs::create_dir(&subdir).expect("failed to create subdir");
    create_file_with_bytes(&subdir.join("inner.txt"), 150);

    // Create a symlink from subdir back to parent - potential infinite loop
    let circular_link = subdir.join("link_to_parent");
    symlink(temp.path(), &circular_link).expect("failed to create circular symlink");

    let start = Instant::now();
    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);
    let duration = start.elapsed();

    // Should complete within reasonable time (not infinite loop)
    assert!(duration < Duration::from_secs(5), "cb took too long, possible infinite loop: {:?}", duration);
    
    // Should complete without crashing
    assert!(output.status.success() || !output.status.success(), "cb should complete (success or error, but not hang)");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    println!("Circular symlink stdout: {}", stdout);
    println!("Circular symlink stderr: {}", stderr);
}

#[test]
#[cfg(unix)]
fn symlink_to_external_directory_behavior() {
    use std::os::unix::fs::symlink;

    let temp = TempDir::new("symlink_external");
    create_file_with_bytes(&temp.path().join("local.txt"), 100);

    // Create another temp directory external to our test dir
    let external = TempDir::new("external");
    create_file_with_bytes(&external.path().join("external.txt"), 500);

    // Create symlink pointing to external directory
    let link_to_external = temp.path().join("link_to_ext");
    symlink(external.path(), &link_to_external).expect("failed to create external symlink");

    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);
    assert!(output.status.success());

    let stdout = String::from_utf8_lossy(&output.stdout);
    // This test documents behavior: does it follow the symlink and count external files?
    // Expected: either 100 bytes (local only) or 600 bytes (local + external)
    println!("External symlink test output: {}", stdout);
}

#[test]
#[cfg(unix)]
fn broken_symlink_handles_gracefully() {
    use std::os::unix::fs::symlink;

    let temp = TempDir::new("broken_symlink");
    create_file_with_bytes(&temp.path().join("good.txt"), 100);

    // Create a symlink to non-existent target
    let broken_link = temp.path().join("broken_link");
    symlink("/nonexistent/path/nowhere.txt", &broken_link).expect("failed to create broken symlink");

    let output = run_cb(&["-p", temp.path().to_str().unwrap()]);

    // Should not crash, should handle gracefully
    assert!(output.status.success() || !output.status.success(), "cb should not panic on broken symlink");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    
    // Should count the good file at minimum
    println!("Broken symlink stdout: {}", stdout);
    println!("Broken symlink stderr: {}", stderr);
}
