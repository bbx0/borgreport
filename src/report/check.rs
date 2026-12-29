// SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
// SPDX-License-Identifier: GPL-3.0-or-later

use crate::{
    borg,
    report::{CheckSection, Record, Report, Tabular, TabularCellAlignment},
    utils::with_brackets_or,
};
use anyhow::Result;
use human_repr::HumanDuration;

/// Convert a `borg check` result into a report. When `None` is given an empty entry is made.
pub fn borg_check<O>(
    repo_name: &str,
    archive_glob: Option<&str>,
    archive_name: Option<&str>,
    check_result: O,
) -> Report
where
    O: Into<Option<Result<borg::Check>>>,
{
    let mut report = Report::new();
    match check_result.into() {
        Some(Ok(borg::Check { output })) => {
            report.checks.push(Record::new(
                repo_name,
                archive_glob,
                Check {
                    archive_name: archive_name.map(ToString::to_string),
                    duration: output.duration,
                    status: output.status,
                },
            ));
            if !output.stdout.is_empty() {
                report.add_warning(repo_name, archive_glob, &output.stdout);
            }
            if let Some(msg) = output.error_message() {
                report.add_error(repo_name, archive_glob, msg);
            }
        }
        Some(Err(e)) => {
            // Add all borg log messages to the error section
            report.add_error(repo_name, archive_glob, format!("{e:#}"));
            report
                .checks
                .push(Record::new(repo_name, archive_glob, None));
        }
        None => report
            .checks
            .push(Record::new(repo_name, archive_glob, None)),
    }
    report
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Check {
    /// A check can be done for a whole repository or a single archive
    pub archive_name: Option<String>,
    pub duration: jiff::SignedDuration,
    pub status: std::process::ExitStatus,
}

impl Tabular for CheckSection {
    const TABLE_HEADER: &[&str] = &["Repository", "Archive", "Duration", "Okay"];
    const TABLE_ALIGNMENT: &[TabularCellAlignment] = &[
        TabularCellAlignment::Left,
        TabularCellAlignment::Left,
        TabularCellAlignment::Right,
        TabularCellAlignment::Right,
    ];

    fn table_preface(&self) -> Vec<&str> {
        if self.iter().any(|r| r.value().is_none()) {
            return vec!["Some repositories could not be checked due to previous errors."];
        }
        vec![]
    }

    fn table_row_iter(&self) -> impl Iterator<Item = Vec<String>> {
        self.iter().map(|r| {
            r.value().map_or_else(
                || {
                    vec![
                        r.repository.clone(),
                        with_brackets_or(r.archive_glob.as_deref(), "-"),
                        "-".to_string(),
                        "-".to_string(),
                    ]
                },
                |check| {
                    vec![
                        r.repository.clone(),
                        check.archive_name.clone().unwrap_or_else(String::new),
                        check.duration.as_secs_f64().human_duration().to_string(),
                        if check.status.success() { "yes" } else { "no" }.to_string(),
                    ]
                },
            )
        })
    }
}
