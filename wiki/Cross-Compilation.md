# Cross-Compilation

## Supported Targets

The `SUPPORTED_TARGETS` constant lists every target triple the build system
accepts:

| Target triple | Architecture | libc |
|---|---|---|
| `x86_64-unknown-linux-gnu` | x86-64 | glibc |
| `aarch64-unknown-linux-gnu` | ARM64 | glibc |
| `armv7-unknown-linux-gnueabihf` | ARMv7 hard-float | glibc |
| `riscv64gc-unknown-linux-gnu` | RISC-V 64 | glibc |
| `x86_64-unknown-linux-musl` | x86-64 | musl |
| `aarch64-unknown-linux-musl` | ARM64 | musl |

## `is_cross()`

`BuildOptions::is_cross()` returns `true` when the requested target triple
differs from the host triple detected at runtime.

```rust
let opts = BuildOptions {
    target: Some("aarch64-unknown-linux-gnu".to_string()),
    ..BuildOptions::default()
};
if opts.is_cross() {
    println!("cross-compiling for aarch64");
}
```

## `cross_env()`

Returns the environment variable overrides to apply for a cross build.
Currently returns `CARGO_BUILD_TARGET=<triple>` for cross builds, empty for
host builds.

```rust
for (key, val) in opts.cross_env() {
    std::env::set_var(key, val);
}
```

## Invoking for aarch64

Set `target` in your `build.toml`:

```toml
[build_options]
target = "aarch64-unknown-linux-gnu"
```

Or pass the manifest with the target pre-set:

```sh
sigma-build --manifest build.toml build
```

`validate_target()` rejects any target not in `SUPPORTED_TARGETS` with
`BuildError::Config`.

## Notes

The cross-compilation support in this component is limited to validating the
target triple and setting the `CARGO_BUILD_TARGET` environment variable.
Actually invoking a cross-compiler toolchain (e.g. `aarch64-linux-gnu-gcc`)
is not automated in this version; it is a known gap listed in
[Development](Development.md).
