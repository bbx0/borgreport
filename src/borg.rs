// SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{Context, Result, bail};
use std::{ffi::OsStr, path::PathBuf};

use crate::{
    Repository,
    borg_json::{self, Archive, Cache},
    utils,
};

/// All borg timestamps are UTC
pub const BORG_TZ: &str = "UTC";

/// Required Borg env vars (cannot be overridden by a repository)
#[cfg(any(target_os = "linux", target_os = "freebsd", target_os = "openbsd"))]
const BORG_REQUIRED_ENV: [(&str, &str); 2] = [("LC_ALL", "C.UTF-8"), ("TZ", BORG_TZ)];
#[cfg(target_os = "macos")]
const BORG_REQUIRED_ENV: [(&str, &str); 4] = [
    ("LC_ALL", ""), // empty counts as unset, else it overrides the others
    ("LANG", "C"),
    ("LC_CTYPE", "UTF-8"), // the usual name on macOS, see PEP 538
    ("TZ", BORG_TZ),
];

/// Required default Borg common args
const BORG_COMMON_ARGS: [&str; 0] = [];
//const BORG_COMMON_ARGS: [&str; 1] = ["--log-json"];

/// Wrapper to hold BORG_* env vars as key=value pairs
pub type Env = std::collections::BTreeMap<String, String>;

/// A finished borg call: like `std::process::Output`, but in unicode and with arguments and duration
pub struct Output {
    /// Arguments borg was called with
    args: String,
    pub status: std::process::ExitStatus,
    pub stdout: String,
    pub stderr: String,
    /// command execution time
    pub duration: jiff::SignedDuration,
}
impl Output {
    /// Returns stderr or, if borg failed silently (e.g. was killed), a message with the exit status
    pub fn error_message(&self) -> Option<String> {
        if !self.stderr.is_empty() {
            Some(self.stderr.clone())
        } else if !self.status.success() {
            Some(format!("borg {} failed ({})", self.args, self.status))
        } else {
            None
        }
    }
}

/// Response of the `borg info` command
pub struct Info {
    pub output: Output,
    pub archives: Vec<Archive>,
    pub cache: Cache,
}

/// Response of the `borg check` command
pub struct Check {
    pub output: Output,
}

/// Response of the `borg compact` command
pub struct Compact {
    pub output: Output,
    /// Freed bytes after compacting the repository. Borg returns human-friendly numbers (e.g. kB). The value is not precise.
    pub freed_bytes: Option<u64>,
}

/// Wrapper to call the borg binary on OS level
pub struct Borg<'a> {
    bin: &'a PathBuf,
    env: &'a Env,
}

impl<'a> From<&'a Repository> for Borg<'a> {
    /// Create new borg instance with a scoped environment
    fn from(repo: &'a Repository) -> Self {
        Borg {
            bin: &repo.borg_binary,
            env: &repo.env,
        }
    }
}

impl Borg<'_> {
    /// Execute borg with given arguments and env scope
    fn exec<I, S>(&self, args: I) -> Result<Output>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<OsStr>,
    {
        let mut command = std::process::Command::new(self.bin);
        // Collect all present BORG_* vars and remove them from process scope
        // remove systemd NOTIFY_SOCKET as precaution since borgreport emits a status by itself
        std::env::vars_os()
            .filter_map(|(k, _)| k.into_string().ok())
            .filter(|k| k.starts_with("BORG_") || k.eq("NOTIFY_SOCKET"))
            .for_each(|k| {
                command.env_remove(k);
            });
        // Run the command and measure the duration (monotonic clock)
        let start = std::time::Instant::now();
        let output = command
            .envs(self.env)
            .envs(BORG_REQUIRED_ENV)
            .args(BORG_COMMON_ARGS)
            .args(args)
            .output()
            .context(format!(
                "Failed to execute borg binary: `{}`",
                self.bin.display()
            ))?;
        let duration = jiff::SignedDuration::try_from(start.elapsed())
            .context("Failed to convert the borg execution time")?;

        let args: Vec<_> = command.get_args().map(OsStr::to_string_lossy).collect();

        // Convert output to unicode
        Ok(Output {
            args: args.join(" "),
            status: output.status,
            stderr: String::from_utf8(output.stderr)
                .context("Failed to convert borg stderr into an UTF-8 String!")?,
            stdout: String::from_utf8(output.stdout)
                .context("Failed to convert borg stdout into an UTF-8 String!")?,
            duration,
        })
    }

    /// Query borg info command
    pub fn info(&self, archive_glob: Option<&str>) -> Result<Info> {
        let mut args = vec!["--bypass-lock", "info"];
        if let Some(glob) = archive_glob {
            args.extend(["--glob-archives", glob]);
        }
        args.extend(["--last", "1", "--json", "::"]);

        let output = self.exec(args)?;

        if output.status.success() {
            let borg_json::Info { archives, cache } = serde_json::from_str(&output.stdout)
                .context("Failed to parse JSON response of `borg info` command in serde!")?;
            Ok(Info {
                output,
                archives,
                cache,
            })
        } else if output.stderr.contains("is not JSON serializable") {
            // Known borg 1.1.x bug, see issue #1
            bail!(
                "{}\nHint: This is a known bug of `borg info --json` in borg 1.1.x. Use borg >= 1.2 via `--borg-binary` or `BORGREPORT_BORG_BINARY`.",
                output.stderr.trim_end()
            );
        } else {
            bail!(output.error_message().unwrap_or_default());
        }
    }

    /// Check an archive in the repo: `borg check ::<ARCHIVE>` or the whole repo otherwise
    pub fn check<T>(&self, archive_name: Option<&str>, check_opts: &[T]) -> Result<Check>
    where
        T: AsRef<str>,
    {
        let mut args = vec!["check"];
        args.extend(check_opts.iter().map(AsRef::as_ref));

        let repository_or_archive = format!("::{}", archive_name.unwrap_or_default());
        args.push(repository_or_archive.as_str());

        let output = self.exec(args)?;

        Ok(Check { output })
    }

    /// Compact a repository to free space
    pub fn compact<T>(&self, compact_opts: &[T]) -> Result<Compact>
    where
        T: AsRef<str>,
    {
        // --info (== --verbose) is required to write the freed bytes to stderr as a log message
        let mut args = vec!["--info", "compact"];
        args.extend(compact_opts.iter().map(AsRef::as_ref));

        let output = self.exec(args)?;

        // Get the freed bytes from stderr and remove the line.
        let mut freed_bytes = Option::default();
        let mut stderr = String::new();
        for line in output.stderr.lines() {
            if freed_bytes.is_none()
                && let Some(bytes) = utils::first_typed_bytes(line)
            {
                freed_bytes = Some(bytes);
                continue;
            }
            stderr.push_str(line);
            stderr.push('\n');
        }

        Ok(Compact {
            output: Output { stderr, ..output },
            freed_bytes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_failure_has_an_error_message() {
        // `false` fails without any output
        let borg = Borg {
            bin: &"false".into(),
            env: &Env::new(),
        };
        let check = borg.check::<&str>(None, &[]).ok();
        assert_eq!(
            check.and_then(|c| c.output.error_message()).as_deref(),
            Some("borg check :: failed (exit status: 1)")
        );
    }
}
