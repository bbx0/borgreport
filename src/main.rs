// SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
// SPDX-License-Identifier: GPL-3.0-or-later

#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::panic_in_result_fn
)]
#![warn(clippy::pedantic, clippy::nursery)]

use crate::{
    borg::Borg,
    format::{HtmlFmt, MetricsFmt, TextFmt},
    report::Report,
    repository::Repository,
    utils::{ResultCollectErr, send_mail},
};
use anyhow::{Context, Result, bail};
use std::{fmt::Write, io::IsTerminal, path::PathBuf};

mod borg;
mod borg_json;
mod cli;
mod format;
mod report;
mod repository;
mod utils;

/// Emit status information to the caller
/// - If a terminal is attached, print a message and return the cursor to the begin of line.
///   The message gets whitespace filled and truncated at 76 chars.
/// - If `NOTIFY_SOCKET` is set, emit the message to systemd
fn emit_progress(msg: &str) {
    if !cli::report_args().no_progress {
        // Emit to console, if a terminal is attached
        if std::io::stderr().is_terminal() {
            eprint!("{msg:<76.76}\r");
        }

        // Emit status to systemd, if env NOTIFY_SOCKET is set (and any discard errors)
        #[cfg(target_os = "linux")]
        let _ = sd_notify::notify(&[sd_notify::NotifyState::Status(msg)]);
    }
}

/// Collect all *.env files from given directories and return them sorted
fn collect_env_files<'a>(env_dirs: impl IntoIterator<Item = &'a PathBuf>) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = Vec::new();
    for env_dir in env_dirs {
        files.extend(
            std::fs::read_dir(env_dir)
                .with_context(|| format!("Cannot open env directory: {}", env_dir.display()))?
                .filter_map(std::result::Result::ok)
                .filter_map(|entry| entry.path().is_file().then_some(entry.path()))
                .filter(|path| {
                    path.extension()
                        .is_some_and(|ext| ext.eq_ignore_ascii_case("env"))
                }),
        );
    }
    files.sort_unstable();
    Ok(files)
}

/// Create a report for a single `Repository`
fn create_report(repo: &Repository) -> Report {
    let mut report = Report::new();
    let borg = Borg::from(repo);

    // Process all archive_globs or process `None` when no filter is given
    let mut archive_globs = repo.archive_globs.clone().into_iter().peekable();
    loop {
        let archive_glob = archive_globs.next();
        let archive_glob = archive_glob.as_deref();

        // Query `borg info` on the repository
        let info_result = borg.info(archive_glob);

        // Add the borg info result to the report
        report.append(report::borg_info(&repo.name, archive_glob, &info_result));

        // Perform sanity checks
        if let Ok(info_result) = &info_result {
            report.append(report::sanity_check(
                &repo.name,
                archive_glob,
                info_result,
                repo.max_age_hours,
            ));
        }

        // Query `borg check` on the archives
        if repo.run_check {
            match &info_result {
                Ok(info) if !info.archives.is_empty() => {
                    for archive in &info.archives {
                        report.append(report::borg_check(
                            &repo.name,
                            archive_glob,
                            Some(&archive.name),
                            borg.check(Some(&archive.name), &repo.check_options),
                        ));
                    }
                }
                // Check the whole repository, when there are no archives found (and no glob was given initially)
                // -> An empty repository can also be checked.
                Ok(_) if archive_glob.is_none() => report.append(report::borg_check(
                    &repo.name,
                    archive_glob,
                    None,
                    borg.check(None, &repo.check_options),
                )),
                // Everything else should render as an empty entry
                _ => report.append(report::borg_check(&repo.name, archive_glob, None, None)),
            }
        }

        if archive_globs.peek().is_none() {
            break;
        }
    }

    // Run `borg compact` on the repository
    if repo.run_compact {
        if report.has_warning_or_error_for(&repo.name) {
            report.append(report::borg_compact(&repo.name, None));
        } else {
            report.append(report::borg_compact(
                &repo.name,
                borg.compact(&repo.compact_options),
            ));
        }
    }

    report
}

#[expect(clippy::too_many_lines)]
fn main() -> Result<()> {
    // Collect the command line options
    let args = cli::report_args();

    // Find all *.env files and parse them into a `Repository` configuration
    let mut repositories = collect_env_files(args.env_dirs.iter().copied())?
        .iter()
        .map(Repository::from_env_file)
        .collect::<Result<Vec<Repository>>>()?;

    // A single repository can be passed directly
    let mut repo_from_env: Option<String> = None;
    if let Some(repo_name) = args.env_inherit {
        repo_from_env = Some(repo_name.clone());
    }
    // If neither --env-dir nor --env-inherit are provided:
    // Fallback to inherit an unnamed repository using the final path component as repo name.
    else if args.env_dirs.is_empty() {
        if let Some(repo_name) = std::env::var_os("BORG_REPO")
            .map(std::path::PathBuf::from)
            .as_deref()
            .and_then(std::path::Path::file_name)
            .and_then(std::ffi::OsStr::to_str)
        {
            repo_from_env = Some(repo_name.to_string());
        } else {
            bail!("No value for 'BORG_REPO' was provided. For more information, try '--help'.");
        }
    }

    if let Some(repo_name) = repo_from_env {
        repositories.push(Repository::from_env(
            repo_name,
            std::env::vars_os()
                // Ignore BORG_* vars, which are not unicode
                .filter_map(|(k, v)| k.into_string().ok().zip(v.into_string().ok()))
                .filter(|(k, _)| k.starts_with("BORG_"))
                .collect(),
        )?);
    }

    // Confirm service startup after parsing all files and directories
    #[cfg(target_os = "linux")]
    sd_notify::notify(&[sd_notify::NotifyState::Ready])?;

    let mut report = Report::new();
    if repositories.is_empty() {
        report.add_warning(
            "",
            None,
            format!("No *.env files found in {:?}", args.env_dirs),
        );
    }
    for repo in repositories {
        emit_progress(&format!("Process repository: {:?}", repo.name));
        report.append(create_report(&repo));
        emit_progress("Done."); // This needs to be a short message to get fully overwritten by the next console message.
    }

    let mut output_attempted = false;
    let mut output_errors = Vec::new();

    // Write text file ?
    if let Some(path) = &args.text_file {
        output_attempted = true;
        TextFmt::new(&report)
            .write_file(path)
            .with_context(|| format!("Cannot write text to file: {}", path.display()))
            .ok_collect_err(&mut output_errors);
    }

    // Write html file ?
    if let Some(path) = &args.html_file {
        output_attempted = true;
        HtmlFmt::new(&report)
            .write_file(path)
            .with_context(|| format!("Cannot write html to file: {}", path.display()))
            .ok_collect_err(&mut output_errors);
    }

    // Write metrics file ?
    if let Some(path) = &args.metrics_file {
        output_attempted = true;
        MetricsFmt::new(&report)
            .write_file(path)
            .with_context(|| format!("Cannot write metrics to file: {}", path.display()))
            .ok_collect_err(&mut output_errors);
    }

    // Send report per mail ?
    if let Some(mail_to) = &args.mail_to {
        output_attempted = true;
        let mut suffix = vec![];
        if report.has_errors() {
            suffix.push(format!("Errors:{}", report.count_errors()));
        }
        if report.has_warnings() {
            suffix.push(format!("Warnings:{}", report.count_warnings()));
        }
        send_mail(
            mail_to,
            args.mail_from,
            &format!(
                "Backup report ({}) {}",
                jiff::ZonedDateTime::now().date(),
                suffix.join(" ")
            ),
            TextFmt::new(&report).to_string().as_str(),
            HtmlFmt::new(&report).to_string().as_str(),
        )
        .ok_collect_err(&mut output_errors);
    }

    // Print to stdout, if no other output target was given
    if !output_attempted {
        TextFmt::new(&report)
            .write_file(&PathBuf::from("-"))
            .context("Cannot write text to stdout")
            .ok_collect_err(&mut output_errors);
    }

    // Raise an Error, if any output failed
    if !output_errors.is_empty() {
        let mut msg = String::from("Output operation failed");
        for error in &output_errors {
            write!(msg, "\n  {error:#}")?;
        }
        bail!(msg);
    }

    // Announce service shutdown, if we are a systemd service
    #[cfg(target_os = "linux")]
    sd_notify::notify(&[sd_notify::NotifyState::Stopping])?;

    Ok(())
}
