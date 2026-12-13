use proptest::prelude::*;
use sigmaos_build_system::{
    sha256_file, BuildError, BuildManifest, BuildOptions, BuildVerifier, VerificationResult,
};
use std::fs;
use std::io::Write;

/// Arbitrary BuildOptions for property tests.
fn arb_build_options() -> impl Strategy<Value = BuildOptions> {
    (
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        prop::option::of("[a-z0-9-]{1,20}-unknown-linux-gnu"),
    )
        .prop_map(
            |(parallel, clean, verbose, reproducible, target)| BuildOptions {
                parallel,
                clean,
                verbose,
                reproducible,
                target,
            },
        )
}

/// Arbitrary BuildManifest for property tests.
fn arb_manifest() -> impl Strategy<Value = BuildManifest> {
    (
        "[a-z][a-z0-9-]{0,19}",
        "[0-9]{1,3}\\.[0-9]{1,3}\\.[0-9]{1,3}",
        ".*",
        prop::collection::vec("[a-z][a-z0-9-]{0,15}", 0..5),
        arb_build_options(),
    )
        .prop_map(
            |(name, version, description, packages, build_options)| BuildManifest {
                name,
                version,
                description,
                packages,
                build_options,
            },
        )
}

// P1: BuildManifest round-trips through TOML without data loss.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]
    #[test]
    fn p1_manifest_toml_roundtrip(manifest in arb_manifest()) {
        let serialized = toml::to_string(&manifest).expect("serialise");
        let back: BuildManifest = toml::from_str(&serialized).expect("deserialise");
        prop_assert_eq!(&manifest.name, &back.name);
        prop_assert_eq!(&manifest.version, &back.version);
        prop_assert_eq!(&manifest.description, &back.description);
        prop_assert_eq!(&manifest.packages, &back.packages);
        prop_assert_eq!(manifest.build_options.parallel, back.build_options.parallel);
        prop_assert_eq!(manifest.build_options.target, back.build_options.target);
    }
}

// P2: validate_target never panics for any Option<String> target.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]
    #[test]
    fn p2_validate_target_is_total(target in prop::option::of(".*")) {
        let opts = BuildOptions {
            target,
            ..BuildOptions::default()
        };
        let result = opts.validate_target();
        // Must be Ok or Err(Config), never panic
        match result {
            Ok(()) => {}
            Err(BuildError::Config(_)) => {}
            Err(e) => prop_assert!(false, "unexpected error variant: {e:?}"),
        }
    }
}

// P3: sha256_file is deterministic — calling twice on the same file returns the same digest.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn p3_sha256_file_deterministic(data in prop::collection::vec(any::<u8>(), 0..1024)) {
        let path = std::env::temp_dir().join(format!(
            "prop-sha256-{}-{}",
            std::process::id(),
            data.len()
        ));
        {
            let mut f = fs::File::create(&path).unwrap();
            f.write_all(&data).unwrap();
        }
        let d1 = sha256_file(&path).expect("first call");
        let d2 = sha256_file(&path).expect("second call");
        let _ = fs::remove_file(&path);
        prop_assert_eq!(d1, d2);
    }
}

// P4: VerificationResult.valid iff errors is empty.
proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn p4_verification_valid_iff_errors_empty(
        name in prop::option::of("[a-z][a-z0-9-]{0,15}"),
        packages in prop::collection::vec("[a-z][a-z0-9-]{0,15}", 0..4),
    ) {
        let root = std::env::temp_dir().join(format!(
            "prop-verify-{}-{}",
            std::process::id(),
            packages.len()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let manifest = BuildManifest {
            name: name.unwrap_or_else(|| "test".to_string()),
            version: "1.0.0".to_string(),
            description: String::new(),
            packages: packages.clone(),
            build_options: BuildOptions::default(),
        };

        let verifier = BuildVerifier::new().unwrap();
        let result: VerificationResult = verifier.verify_build_at(&manifest, &root).unwrap();

        // The invariant: valid == errors.is_empty()
        prop_assert_eq!(result.valid, result.errors.is_empty());
        let _ = fs::remove_dir_all(&root);
    }
}
