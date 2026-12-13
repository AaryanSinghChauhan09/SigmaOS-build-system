#![forbid(unsafe_code)]

pub mod builder;
pub mod checksum;
pub mod error;
pub mod package;
pub mod tools;
pub mod verifier;

pub use builder::{
    BuildManifest, BuildOptions, BuildResult, BuildSystem, VerificationResult, SUPPORTED_TARGETS,
};
pub use checksum::sha256_file;
pub use error::BuildError;
pub use package::{PackageBuilder, PackageFormat, PackageResult};
pub use verifier::BuildVerifier;
