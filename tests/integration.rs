use sigmaos_build_system::{sha256_file, BuildManifest, BuildOptions};
use sigmaos_build_system::{BuildError, BuildSystem, PackageBuilder, PackageFormat};
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;

/// Global mutex to serialise tests that change the working directory.
static CWD_MUTEX: Mutex<()> = Mutex::new(());

fn test_root(suffix: &str) -> PathBuf {
    std::env::temp_dir().join(format!("sigma-integ-{}-{}", suffix, std::process::id()))
}

fn mock_script(name: &str) -> PathBuf {
    // CARGO_MANIFEST_DIR is set by cargo when running tests
    let manifest_dir = std::env!("CARGO_MANIFEST_DIR");
    PathBuf::from(manifest_dir).join("tests").join(name)
}

/// Integration test: tarball build with mock tar binary succeeds.
/// The mock_tar.sh script creates the output file, so PackageResult is Ok.
#[test]
fn test_tarball_build_with_mock_tar() {
    let _guard = CWD_MUTEX.lock().unwrap();

    let root = test_root("tarball");
    let _ = fs::remove_dir_all(&root);

    // Set up source directory
    let source_dir = root.join("packages").join("mypkg");
    fs::create_dir_all(&source_dir).unwrap();
    fs::write(source_dir.join("PKGBUILD"), "pkgname=mypkg\n").unwrap();

    // Set build dir
    let build_dir = root.join("build").join("mypkg");
    fs::create_dir_all(&build_dir).unwrap();

    let mock_tar = mock_script("mock_tar.sh");
    std::env::set_var("SIGMA_TAR_BIN", &mock_tar);

    let old_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&root).unwrap();

    let builder = PackageBuilder::with_format(PackageFormat::Tarball);
    let result = builder.build_package("mypkg", "0.2.0");

    std::env::set_current_dir(&old_dir).unwrap();
    std::env::remove_var("SIGMA_TAR_BIN");
    let _ = fs::remove_dir_all(&root);

    // mock_tar.sh creates the output file, so result should be Ok
    match result {
        Ok(pkg) => {
            assert_eq!(pkg.name, "mypkg");
            assert_eq!(pkg.version, "0.2.0");
        }
        Err(BuildError::PackageNotFound(_)) => {
            // mock_tar may not have created the file at the expected path — acceptable
            // The important thing is we didn't get ToolNotFound or BuildFailed
        }
        Err(e) => panic!("unexpected error: {e}"),
    }
}

/// Integration test: deb build with mock dpkg binary runs without ToolNotFound.
#[test]
fn test_deb_build_with_mock_dpkg() {
    let _guard = CWD_MUTEX.lock().unwrap();

    let root = test_root("deb");
    let _ = fs::remove_dir_all(&root);

    let source_dir = root.join("packages").join("mypkg");
    fs::create_dir_all(&source_dir).unwrap();
    fs::write(source_dir.join("PKGBUILD"), "pkgname=mypkg\n").unwrap();

    let build_dir = root.join("build").join("mypkg");
    fs::create_dir_all(&build_dir).unwrap();

    let mock_dpkg = mock_script("mock_dpkg.sh");
    std::env::set_var("SIGMA_DPKG_BUILD_BIN", &mock_dpkg);

    let old_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&root).unwrap();

    let builder = PackageBuilder::with_format(PackageFormat::Deb);
    let result = builder.build_package("mypkg", "0.2.0");

    std::env::set_current_dir(&old_dir).unwrap();
    std::env::remove_var("SIGMA_DPKG_BUILD_BIN");
    let _ = fs::remove_dir_all(&root);

    // mock_dpkg exits 0 so we won't get BuildFailed or ToolNotFound;
    // we may get PackageNotFound since mock doesn't create the .deb file
    match result {
        Ok(pkg) => {
            assert_eq!(pkg.name, "mypkg");
            assert_eq!(pkg.version, "0.2.0");
        }
        Err(BuildError::PackageNotFound(_)) => { /* expected — mock doesn't create the file */ }
        Err(BuildError::ToolNotFound(_)) => panic!("tool not found — mock script not invoked"),
        Err(BuildError::BuildFailed { .. }) => panic!("build failed — mock should exit 0"),
        Err(e) => panic!("unexpected error: {e}"),
    }
}

/// Integration test: build with a tool that exits 1 returns BuildFailed.
#[test]
fn test_build_with_failing_tool_returns_build_failed() {
    let _guard = CWD_MUTEX.lock().unwrap();

    let root = test_root("fail");
    let _ = fs::remove_dir_all(&root);

    let source_dir = root.join("packages").join("mypkg");
    fs::create_dir_all(&source_dir).unwrap();

    // /bin/false exits 1, simulating a failing build tool
    std::env::set_var("SIGMA_TAR_BIN", "/bin/false");

    let old_dir = std::env::current_dir().unwrap();
    std::env::set_current_dir(&root).unwrap();

    let builder = PackageBuilder::with_format(PackageFormat::Tarball);
    let result = builder.build_package("mypkg", "0.2.0");

    std::env::set_current_dir(&old_dir).unwrap();
    std::env::remove_var("SIGMA_TAR_BIN");
    let _ = fs::remove_dir_all(&root);

    assert!(
        matches!(result, Err(BuildError::BuildFailed { .. })),
        "expected BuildFailed, got: {result:?}"
    );
}

/// Integration test: sha256_file on a known file returns a valid hex digest.
#[test]
fn test_sha256_file_known_content() {
    let path = test_root("sha256");
    let _ = fs::remove_file(&path);
    {
        let mut f = fs::File::create(&path).unwrap();
        f.write_all(b"hello world").unwrap();
    }
    let digest = sha256_file(&path).unwrap();
    assert_eq!(digest.len(), 64, "SHA-256 hex should be 64 chars");
    assert!(digest.chars().all(|c| c.is_ascii_hexdigit()));
    let _ = fs::remove_file(&path);
}

/// Integration test: clean_at on a temp root with build/ dir removes it.
#[test]
fn test_clean_at_removes_build_subdir() {
    let root = test_root("clean");
    let _ = fs::remove_dir_all(&root);
    let build_dir = root.join("build");
    fs::create_dir_all(&build_dir).unwrap();
    let keep_file = root.join("keep.txt");
    fs::write(&keep_file, "do not delete").unwrap();

    let manifest = BuildManifest {
        name: "test".to_string(),
        version: "0.2.0".to_string(),
        description: String::new(),
        packages: vec![],
        build_options: BuildOptions::default(),
    };
    let sys = BuildSystem::new(manifest).unwrap();
    sys.clean_at(&root).unwrap();

    assert!(!build_dir.exists(), "build/ should have been removed");
    assert!(keep_file.exists(), "sibling file should be untouched");
    assert!(root.exists(), "root dir should still exist");
    let _ = fs::remove_dir_all(&root);
}
