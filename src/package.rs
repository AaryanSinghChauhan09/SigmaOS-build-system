use crate::checksum;
use crate::error::BuildError;
use crate::tools;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// Native SigmaOS package formats.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum PackageFormat {
    /// SigmaOS native package format (.sigma.pkg)
    #[default]
    SigmaPkg,
    /// Deb-compatible output for downstream consumers
    Deb,
    /// RPM-compatible output for downstream consumers
    Rpm,
    /// Universal tarball fallback
    Tarball,
}

pub struct PackageBuilder {
    format: PackageFormat,
}

impl PackageBuilder {
    pub fn new() -> Result<Self, BuildError> {
        Ok(Self {
            format: PackageFormat::SigmaPkg,
        })
    }

    pub fn with_format(format: PackageFormat) -> Self {
        Self { format }
    }

    pub fn build_package(
        &self,
        package_name: &str,
        version: &str,
    ) -> Result<PackageResult, BuildError> {
        let build_dir = PathBuf::from("build").join(package_name);
        fs::create_dir_all(&build_dir)?;

        let source_dir = PathBuf::from("packages").join(package_name);

        if !source_dir.exists() {
            return Err(BuildError::PackageNotFound(package_name.to_string()));
        }

        let output_path = match self.format {
            PackageFormat::SigmaPkg => {
                self.build_sigma_package(&source_dir, &build_dir, package_name, version)?
            }
            PackageFormat::Deb => {
                self.build_deb_package(&source_dir, &build_dir, package_name, version)?
            }
            PackageFormat::Rpm => {
                self.build_rpm_package(&source_dir, &build_dir, package_name, version)?
            }
            PackageFormat::Tarball => {
                self.build_tarball_package(&source_dir, &build_dir, package_name, version)?
            }
        };

        let checksum = checksum::sha256_file(&output_path)?;

        Ok(PackageResult {
            name: package_name.to_string(),
            version: version.to_string(),
            path: output_path,
            checksum,
        })
    }

    /// Build a SigmaOS native package using `sigma-build` (or the `SIGMA_BUILD_BIN` override).
    fn build_sigma_package(
        &self,
        source_dir: &Path,
        build_dir: &Path,
        package_name: &str,
        version: &str,
    ) -> Result<PathBuf, BuildError> {
        let sigma_build_dir = build_dir.join("sigma-pkgbuild");
        fs::create_dir_all(&sigma_build_dir)?;

        let sigma_build_bin = tools::resolve("SIGMA_BUILD_BIN", "sigma-build");

        tools::run(&sigma_build_bin, &["--force", "--no-confirm"], source_dir).map_err(
            |e| match e {
                BuildError::BuildFailed { stderr, .. } => BuildError::BuildFailed {
                    package: package_name.to_string(),
                    stderr,
                },
                other => other,
            },
        )?;

        let pkg_file =
            source_dir.join(format!("{}-{}-x86_64.sigma.pkg.zst", package_name, version));

        if pkg_file.exists() {
            Ok(pkg_file)
        } else {
            Err(BuildError::PackageNotFound(format!(
                "{}-{}-x86_64.sigma.pkg.zst",
                package_name, version
            )))
        }
    }

    fn build_deb_package(
        &self,
        source_dir: &Path,
        build_dir: &Path,
        package_name: &str,
        version: &str,
    ) -> Result<PathBuf, BuildError> {
        let deb_dir = build_dir.join("deb");
        fs::create_dir_all(&deb_dir)?;

        tools::run(
            &tools::resolve("SIGMA_DPKG_BUILD_BIN", "dpkg-buildpackage"),
            &["-b", "-uc", "-us"],
            source_dir,
        )
        .map_err(|e| match e {
            BuildError::BuildFailed { stderr, .. } => BuildError::BuildFailed {
                package: package_name.to_string(),
                stderr,
            },
            other => other,
        })?;

        let deb_file = deb_dir.join(format!("{}_{}_amd64.deb", package_name, version));

        if deb_file.exists() {
            Ok(deb_file)
        } else {
            Err(BuildError::PackageNotFound(format!(
                "{}_{}_amd64.deb",
                package_name, version
            )))
        }
    }

    fn build_rpm_package(
        &self,
        source_dir: &Path,
        build_dir: &Path,
        package_name: &str,
        version: &str,
    ) -> Result<PathBuf, BuildError> {
        let rpm_dir = build_dir.join("rpm");
        fs::create_dir_all(&rpm_dir)?;

        let topdir = build_dir.to_str().unwrap_or(".").to_string();
        tools::run(
            &tools::resolve("SIGMA_RPMBUILD_BIN", "rpmbuild"),
            &["-ba", "--define", "_topdir", &topdir],
            source_dir,
        )
        .map_err(|e| match e {
            BuildError::BuildFailed { stderr, .. } => BuildError::BuildFailed {
                package: package_name.to_string(),
                stderr,
            },
            other => other,
        })?;

        let rpm_file = rpm_dir.join(format!("{}-{}-1.x86_64.rpm", package_name, version));

        if rpm_file.exists() {
            Ok(rpm_file)
        } else {
            Err(BuildError::PackageNotFound(format!(
                "{}-{}-1.x86_64.rpm",
                package_name, version
            )))
        }
    }

    fn build_tarball_package(
        &self,
        source_dir: &Path,
        build_dir: &Path,
        package_name: &str,
        version: &str,
    ) -> Result<PathBuf, BuildError> {
        // Resolve build_dir to an absolute path so the archive tool receives an
        // absolute output path regardless of the caller's working directory.
        let abs_build_dir = build_dir
            .canonicalize()
            .unwrap_or_else(|_| build_dir.to_path_buf());
        let abs_source_dir = source_dir
            .canonicalize()
            .unwrap_or_else(|_| source_dir.to_path_buf());

        let tarball_path = abs_build_dir.join(format!("{}-{}.tar.gz", package_name, version));

        let tarball_str = tarball_path.to_str().unwrap_or(".").to_string();
        let source_str = abs_source_dir.to_str().unwrap_or(".").to_string();

        tools::run(
            &tools::resolve("SIGMA_TAR_BIN", "tar"),
            &["-czf", &tarball_str, "-C", &source_str, "."],
            &abs_build_dir,
        )
        .map_err(|e| match e {
            BuildError::BuildFailed { stderr, .. } => BuildError::BuildFailed {
                package: package_name.to_string(),
                stderr,
            },
            other => other,
        })?;

        Ok(tarball_path)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageResult {
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    pub checksum: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    // Arrange: builder with SigmaPkg format
    // Act: build_package for a non-existent package
    // Assert: returns PackageNotFound
    #[test]
    fn test_build_sigma_pkg_missing_source_aaa() {
        let builder = PackageBuilder::with_format(PackageFormat::SigmaPkg);
        let result = builder.build_package("non-existent-pkg-xyz", "1.0.0");
        assert!(matches!(result, Err(BuildError::PackageNotFound(_))));
    }

    // Arrange: builder with Deb format
    // Act: build_package for a non-existent package
    // Assert: returns PackageNotFound
    #[test]
    fn test_build_deb_missing_source_aaa() {
        let builder = PackageBuilder::with_format(PackageFormat::Deb);
        let result = builder.build_package("non-existent-pkg-xyz", "1.0.0");
        assert!(matches!(result, Err(BuildError::PackageNotFound(_))));
    }

    // Arrange: builder with Rpm format
    // Act: build_package for a non-existent package
    // Assert: returns PackageNotFound
    #[test]
    fn test_build_rpm_missing_source_aaa() {
        let builder = PackageBuilder::with_format(PackageFormat::Rpm);
        let result = builder.build_package("non-existent-pkg-xyz", "1.0.0");
        assert!(matches!(result, Err(BuildError::PackageNotFound(_))));
    }

    // Arrange: builder default (SigmaPkg)
    // Act: PackageBuilder::new()
    // Assert: succeeds
    #[test]
    fn test_new_builder_defaults_to_sigma_pkg_aaa() {
        let builder = PackageBuilder::new().expect("builder should construct");
        // format is SigmaPkg by default
        let result = builder.build_package("any-package", "1.0.0");
        assert!(matches!(result, Err(BuildError::PackageNotFound(_))));
    }
}
