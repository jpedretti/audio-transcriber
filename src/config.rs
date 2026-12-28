//! Configuration loading with the following precedence (highest first):
//!
//! CLI flags (`--model`) -> environment variables (`WHISPER_MODEL`, `PORT`,
//! `OUTPUT_DIR`) -> `config.toml` -> built-in defaults.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

/// Model used when nothing else overrides it.
pub const DEFAULT_MODEL: &str = "ggml-base.multilingual";
/// Port used when nothing else overrides it.
pub const DEFAULT_PORT: u16 = 8080;

/// Resolved application configuration.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Whisper model name or path.
    pub model: String,
    /// Port the web server listens on.
    pub port: u16,
    /// Directory generated artifacts are written to.
    pub output_dir: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model: DEFAULT_MODEL.to_string(),
            port: DEFAULT_PORT,
            output_dir: default_output_dir(),
        }
    }
}

impl Config {
    /// Load configuration: built-in defaults <- `config.toml` <- environment.
    pub fn load() -> Result<Self> {
        let mut cfg = Self::default();

        if let Some(path) = Self::config_file_path() {
            let text = fs::read_to_string(&path)
                .with_context(|| format!("failed to read {}", path.display()))?;
            cfg = Self::from_toml_str(&text)
                .with_context(|| format!("failed to parse {}", path.display()))?;
        }

        cfg.apply_env_overrides()?;
        cfg.output_dir = PathBuf::from(expand_env_vars(&cfg.output_dir.to_string_lossy()));
        Ok(cfg)
    }

    /// Parse configuration from a TOML string; missing fields fall back to
    /// [`Config::default`].
    pub fn from_toml_str(text: &str) -> Result<Self> {
        toml::from_str(text).context("failed to parse configuration TOML")
    }

    /// Apply `WHISPER_MODEL`, `PORT` and `OUTPUT_DIR` environment overrides.
    pub fn apply_env_overrides(&mut self) -> Result<()> {
        if let Ok(model) = env::var("WHISPER_MODEL") {
            if !model.trim().is_empty() {
                self.model = model;
            }
        }
        if let Ok(port) = env::var("PORT") {
            self.port = port.trim().parse::<u16>().with_context(|| {
                format!("PORT environment variable must be a number, got {port:?}")
            })?;
        }
        if let Ok(dir) = env::var("OUTPUT_DIR") {
            if !dir.trim().is_empty() {
                self.output_dir = PathBuf::from(dir);
            }
        }
        Ok(())
    }

    /// Location of `config.toml`: current directory first, then next to the
    /// executable. `None` when neither exists.
    fn config_file_path() -> Option<PathBuf> {
        let mut candidates = vec![Path::new("config.toml").to_path_buf()];
        if let Ok(exe) = env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("config.toml"));
            }
        }
        candidates.into_iter().find(|path| path.is_file())
    }
}

/// Default output directory: `%USERPROFILE%\Audio Transcriber\generated`.
fn default_output_dir() -> PathBuf {
    match env::var_os("USERPROFILE") {
        Some(home) => PathBuf::from(home)
            .join("Audio Transcriber")
            .join("generated"),
        None => PathBuf::from("Audio Transcriber").join("generated"),
    }
}

/// Expand `%NAME%` environment variable references (e.g. `%USERPROFILE%`).
/// Unresolvable tokens are left as-is.
fn expand_env_vars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(pct) = rest.find('%') {
        out.push_str(&rest[..pct]);
        let after_pct = &rest[pct + 1..];
        match after_pct.find('%') {
            Some(close) => {
                let name = &after_pct[..close];
                out.push_str(&env::var(name).unwrap_or_else(|_| format!("%{name}%")));
                rest = &after_pct[close + 1..];
            }
            None => {
                // Trailing '%' with no closing token: keep it literally.
                out.push('%');
                rest = after_pct;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// Serializes tests that mutate process-global environment variables.
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    /// Run `f` with the given environment variables set (None = unset),
    /// restoring the previous environment afterwards.
    fn with_env_vars(vars: &[(&str, Option<&str>)], f: impl FnOnce()) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved: Vec<(&str, Option<String>)> = Vec::new();
        for (key, value) in vars {
            saved.push((key, env::var(key).ok()));
            match value {
                Some(value) => env::set_var(key, value),
                None => env::remove_var(key),
            }
        }
        f();
        for (key, original) in saved {
            match original {
                Some(value) => env::set_var(key, value),
                None => env::remove_var(key),
            }
        }
    }

    const BUNDLED_CONFIG: &str = include_str!("../config.toml");

    #[test]
    fn bundled_config_has_expected_defaults() {
        let cfg = Config::from_toml_str(BUNDLED_CONFIG).unwrap();
        assert_eq!(cfg.model, "ggml-base.multilingual");
        assert_eq!(cfg.port, 8080);
        // The file stores an unexpanded %USERPROFILE% token; expanding it
        // must yield the built-in default output dir.
        assert_eq!(
            PathBuf::from(expand_env_vars(&cfg.output_dir.to_string_lossy())),
            default_output_dir()
        );
    }

    #[test]
    fn default_config_matches_built_in_values() {
        let cfg = Config::default();
        assert_eq!(cfg.model, DEFAULT_MODEL);
        assert_eq!(cfg.port, DEFAULT_PORT);
        assert!(cfg
            .output_dir
            .ends_with(Path::new("Audio Transcriber/generated")));
    }

    #[test]
    fn missing_toml_fields_fall_back_to_defaults() {
        let cfg = Config::from_toml_str("port = 9999").unwrap();
        assert_eq!(cfg.model, DEFAULT_MODEL);
        assert_eq!(cfg.port, 9999);
        assert_eq!(cfg.output_dir, default_output_dir());
    }

    #[test]
    fn env_overrides_take_precedence_over_file_values() {
        with_env_vars(
            &[
                ("WHISPER_MODEL", Some("ggml-small.en")),
                ("PORT", Some("9090")),
                ("OUTPUT_DIR", Some(r"D:\transcripts")),
            ],
            || {
                let mut cfg = Config::from_toml_str(BUNDLED_CONFIG).unwrap();
                cfg.apply_env_overrides().unwrap();
                assert_eq!(cfg.model, "ggml-small.en");
                assert_eq!(cfg.port, 9090);
                assert_eq!(cfg.output_dir, PathBuf::from(r"D:\transcripts"));
            },
        );
    }

    #[test]
    fn invalid_port_env_var_is_rejected() {
        with_env_vars(&[("PORT", Some("not-a-port"))], || {
            let mut cfg = Config::default();
            let err = cfg.apply_env_overrides().unwrap_err();
            assert!(
                err.to_string().contains("PORT environment variable"),
                "unexpected error: {err:#}"
            );
        });
    }

    #[test]
    fn load_reads_the_shipped_config_file() {
        // cargo test runs with the package root as cwd, so the shipped
        // config.toml is found and parsed.
        with_env_vars(
            &[
                ("WHISPER_MODEL", None),
                ("PORT", None),
                ("OUTPUT_DIR", None),
            ],
            || {
                let cfg = Config::load().unwrap();
                assert_eq!(cfg.model, "ggml-base.multilingual");
                assert_eq!(cfg.port, 8080);
            },
        );
    }

    #[test]
    fn expand_env_vars_resolves_known_and_keeps_unknown_tokens() {
        with_env_vars(&[("AUDIO_TRANSCRIBER_TEST_VAR", Some("expanded"))], || {
            assert_eq!(expand_env_vars("%AUDIO_TRANSCRIBER_TEST_VAR%"), "expanded");
            assert_eq!(expand_env_vars("%NO_SUCH_VAR_XYZ%"), "%NO_SUCH_VAR_XYZ%");
            assert_eq!(expand_env_vars("plain"), "plain");
            assert_eq!(expand_env_vars("trailing%"), "trailing%");
            assert_eq!(
                expand_env_vars(r"%USERPROFILE%\Audio Transcriber"),
                format!(r"{}\Audio Transcriber", env::var("USERPROFILE").unwrap())
            );
        });
    }
}
