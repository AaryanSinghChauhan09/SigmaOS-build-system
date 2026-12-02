use crate::error::BuildError;
use crate::package::PackageBuilder;
use crate::verifier::BuildVerifier;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildManifest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub packages: Vec<String>,
    pub build_options: BuildOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildOptions {
    pub parallel: bool,
    pub clean: bool,
    pub verbose: bool,
    pub reproducible: bool,
    /// Cross-compilation target triple (e.g. `aarch64-unknown-linux-gnu`).
    /// `None` builds for the host.
    #[serde(default)]
    pub target: Option<String>,
}

impl Default for BuildOptions {
    fn default() -> Self {
        Self {
            parallel: true,
            clean: false,
            verbose: false,
            reproducible: true,
            target: None,
        }
    }
}

/// Target triples SigmaOS supports for cross-compilation.
pub const SUPPORTED_TARGETS: &[&str] = &[
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
    "armv7-unknown-linux-gnueabihf",
    "riscv64gc-unknown-linux-gnu",
    "x86_64-unknown-linux-musl",
    "aarch64-unknown-linux-musl",
];

/// Best-effort host triple lookup within the supported set.
fn host_triple() -> Option<&'static str> {
    let arch = std::env::consts::ARCH;
    let env = std::env::consts::OS;
    if env != "linux" {
        return None;
    }
    SUPPORTED_TARGETS.iter().copied().find(|t| {
        t.starts_with(&format!("{arch}-"))
            && if cfg!(target_env = "musl") {
                t.ends_with("-musl")
            } else {
                t.ends_with("-gnu")
            }
    })
}

impl BuildOptions {
    /// Whether this build targets a non-host architecture.
    pub fn is_cross(&self) -> bool {
        match &self.target {
            None => false,
            Some(t) => Some(t.as_str()) != host_triple(),
        }
    }

    /// Validate the target triple against the supported set.
    pub fn validate_target(&self) -> Result<(), BuildError> {
        if let Some(t) = &self.target {
            if !SUPPORTED_TARGETS.contains(&t.as_str()) {
                return Err(BuildError::Config(format!("unsupported cross target: {t}")));
            }
        }
        Ok(())
    }

    /// Environment overrides applied to the build for cross-compilation.
    /// Empty for host builds.
    pub fn cross_env(&self) -> Vec<(String, String)> {
        match &self.target {
            Some(t) if self.is_cross() => vec![("CARGO_BUILD_TARGET".to_string(), t.clone())],
            _ => Vec::new(),
        }
    }
}

pub struct BuildSystem {
    manifest: BuildManifest,
    package_builder: PackageBuilder,
    verifier: BuildVerifier,
}

impl BuildSystem {
    pub fn new(manifest: BuildManifest) -> Result<Self, BuildError> {
        let package_builder = PackageBuilder::new()?;
        let verifier = BuildVerifier::new()?;

        Ok(Self {
            manifest,
            package_builder,
            verifier,
        })
    }

    pub fn load_manifest(path: &PathBuf) -> Result<BuildManifest, BuildError> {
        let content = fs::read_to_string(path)?;
        let manifest: BuildManifest = toml::from_str(&content)?;
        Ok(manifest)
    }

    pub fn build(&self) -> Result<BuildResult, BuildError> {
        self.manifest.build_options.validate_target()?;
        log::info!("Starting build for {}", self.manifest.name);

        if self.manifest.build_options.clean {
            self.clean_build()?;
        }

        let mut built_packages = Vec::new();

        for package in &self.manifest.packages {
            log::info!("Building package: {}", package);
            let package_result = self.package_builder.build_package(package)?;
            built_packages.push(package_result);
        }

        let verification_result = self.verifier.verify_build(&self.manifest)?;

        Ok(BuildResult {
            packages: built_packages,
            verification: verification_result,
        })
    }

    pub fn verify(&self) -> Result<bool, BuildError> {
        let verification = self.verifier.verify_build(&self.manifest)?;
        Ok(verification.valid)
    }

    pub fn clean(&self) -> Result<(), BuildError> {
        self.clean_build()
    }

    pub fn get_manifest(&self) -> &BuildManifest {
        &self.manifest
    }

    fn clean_build(&self) -> Result<(), BuildError> {
        let build_dir = PathBuf::from("build");
        if build_dir.exists() {
            fs::remove_dir_all(&build_dir)?;
        }

        let target_dir = PathBuf::from("target");
        if target_dir.exists() {
            fs::remove_dir_all(&target_dir)?;
        }

        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildResult {
    pub packages: Vec<crate::package::PackageResult>,
    pub verification: VerificationResult,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VerificationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_options_default() {
        let opts = BuildOptions::default();
        assert!(opts.parallel);
        assert!(!opts.clean);
        assert!(!opts.verbose);
        assert!(opts.reproducible);
        assert!(opts.target.is_none());
        assert!(!opts.is_cross());
        assert!(opts.cross_env().is_empty());
        assert!(opts.validate_target().is_ok());
    }

    #[test]
    fn test_supported_targets_nonempty() {
        assert!(!SUPPORTED_TARGETS.is_empty());
        assert!(SUPPORTED_TARGETS.contains(&"x86_64-unknown-linux-gnu"));
        assert!(SUPPORTED_TARGETS.contains(&"aarch64-unknown-linux-gnu"));
    }

    #[test]
    fn test_validate_target_rejects_unknown_triple() {
        let opts = BuildOptions {
            target: Some("mips64-unknown-linux-gnuabi64".to_string()),
            ..BuildOptions::default()
        };
        assert!(matches!(opts.validate_target(), Err(BuildError::Config(_))));
    }

    #[test]
    fn test_validate_target_accepts_supported() {
        for t in SUPPORTED_TARGETS {
            let opts = BuildOptions {
                target: Some((*t).to_string()),
                ..BuildOptions::default()
            };
            assert!(opts.validate_target().is_ok(), "target {t} rejected");
        }
    }

    #[test]
    fn test_cross_env_sets_cargo_build_target() {
        let opts = BuildOptions {
            target: Some("aarch64-unknown-linux-gnu".to_string()),
            ..BuildOptions::default()
        };
        if opts.is_cross() {
            let env = opts.cross_env();
            assert_eq!(env.len(), 1);
            assert_eq!(env[0].0, "CARGO_BUILD_TARGET");
            assert_eq!(env[0].1, "aarch64-unknown-linux-gnu");
        } else {
            // Host happens to be aarch64-gnu: still valid, env may be empty
            assert!(
                opts.cross_env().is_empty() || opts.cross_env()[0].1 == "aarch64-unknown-linux-gnu"
            );
        }
    }

    #[test]
    fn test_target_survives_toml_roundtrip() {
        let opts = BuildOptions {
            target: Some("riscv64gc-unknown-linux-gnu".to_string()),
            ..BuildOptions::default()
        };
        let text = toml::to_string(&opts).unwrap();
        let back: BuildOptions = toml::from_str(&text).unwrap();
        assert_eq!(back.target.as_deref(), Some("riscv64gc-unknown-linux-gnu"));
    }

    #[test]
    fn test_build_manifest_creation() {
        let manifest = BuildManifest {
            name: "test-package".to_string(),
            version: "1.0.0".to_string(),
            description: "Test package".to_string(),
            packages: vec!["pkg1".to_string()],
            build_options: BuildOptions::default(),
        };
        assert_eq!(manifest.name, "test-package");
        assert_eq!(manifest.version, "1.0.0");
        assert_eq!(manifest.packages.len(), 1);
    }

    #[test]
    fn test_verification_result() {
        let result = VerificationResult {
            valid: true,
            errors: vec![],
            warnings: vec![],
        };
        assert!(result.valid);
        assert!(result.errors.is_empty());
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn test_build_result_structure() {
        let result = BuildResult {
            packages: vec![],
            verification: VerificationResult {
                valid: true,
                errors: vec![],
                warnings: vec![],
            },
        };
        assert!(result.verification.valid);
        assert_eq!(result.packages.len(), 0);
    }
}
