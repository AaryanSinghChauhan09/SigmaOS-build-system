use crate::error::BuildError;
use std::path::Path;
use std::process::Command;

/// Resolve an external tool binary path from an env var, with a default.
pub fn resolve(env_var: &str, default: &str) -> String {
    std::env::var(env_var).unwrap_or_else(|_| default.to_string())
}

/// Run a tool; return stdout on success or `BuildError` on failure.
///
/// Maps "not found" OS error to `BuildError::ToolNotFound`;
/// non-zero exit to `BuildError::BuildFailed`.
pub fn run(bin: &str, args: &[&str], cwd: &Path) -> Result<String, BuildError> {
    let output = Command::new(bin)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| {
            if e.kind() == std::io::ErrorKind::NotFound {
                BuildError::ToolNotFound(bin.to_string())
            } else {
                BuildError::Io(e)
            }
        })?;

    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        Err(BuildError::BuildFailed {
            package: bin.to_string(),
            stderr,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn run_true_returns_ok() {
        let result = run("/bin/true", &[], Path::new("."));
        assert!(result.is_ok());
    }

    #[test]
    fn run_nonexistent_returns_tool_not_found() {
        let result = run("/nonexistent-binary-xyz", &[], Path::new("."));
        assert!(matches!(result, Err(BuildError::ToolNotFound(_))));
    }

    #[test]
    fn run_false_returns_build_failed() {
        let result = run("/bin/false", &[], Path::new("."));
        assert!(matches!(result, Err(BuildError::BuildFailed { .. })));
    }
}
