<!-- SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de> -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<!-- markdownlint-configure-file {"MD024": { "siblings_only": true } } -->
# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased](https://github.com/bbx0/borgreport/compare/v0.4.0...HEAD) - 2026-12-30

TBD

## [0.4.0](https://github.com/bbx0/borgreport/compare/v0.3.0...v0.4.0) - 2026-12-30

### Added

- Option `--compact` to perform `borg compact` on a repository. Repositories with errors or warnings are skipped.
- Option `--compact-options` to supply raw `borg compact` options, when `--compact` is enabled.
- Metrics `borgreport_last_report_errors` and `borgreport_last_report_warnings` with the number of errors and warnings in the report.
- Show a hint when `borg info` fails due to a known bug in borg 1.1.x ([#1](https://github.com/bbx0/borgreport/issues/1)).
- RPM packages for `x86_64` and `aarch64`
- Pre-compiled binaries for macOS
- `Makefile` in the Linux and macOS binary archives to install and uninstall `borgreport`

### Changed

- Static Linux binaries are built with `musl` instead of `glibc`
- Use `asciidoc` instead of `help2man` to create the manpage
- Refactored integration tests from `tests.sh` into `cargo test`
- Refactored for consistent use of `jiff::ZonedDateTime` and `jiff::SignedDuration`
- Refactored to distinguish between requested but missing data (due to an error) and empty data (no data). Missing data is now shown as "-" in the report.
- Removed dependencies which require `CC` to make cross-compiling easier
- Adopted changes from REUSE specification 3.3
- Updated to rust edition 2024
- MSRV raised to 1.96
- Updated dependencies (chore)

### Removed

- Shell completions for PowerShell and Elvish

### Fixed

- A failing output (file or mail) no longer prevents the remaining outputs. All output errors are reported together at the end.
- Escape special characters in the HTML report and mail.
- Ignore `TZ` and `LC_ALL` in a repository `*.env` file when calling `borg`. A different `TZ` could shift the backup age.
- Report an error when `borg check` fails silently (e.g. when killed).
- Report the exit status instead of an empty error when `borg info` fails silently.
- Report messages from a successful `borg info` as a warning. They were previously ignored.
- Report the exit status instead of an empty error when `sendmail` fails silently.
- Include the cause when `borg` cannot be executed or its response cannot be parsed.
- Show progress updates only if stderr is a terminal. Previously stdin was checked and progress could end up in a redirected stderr.

## [0.3.0](https://github.com/bbx0/borgreport/compare/v0.2.0...v0.3.0) - 2024-11-12

### Added

- [OpenMetrics](https://github.com/prometheus/OpenMetrics/blob/main/specification/OpenMetrics.md) Text Exporter (Prometheus Metrics)
- Option `--metrics-to` to save metrics in `application/openmetrics-text` format
- Option `--env-inherit` to inherit BORG_* variables for a single repository from the active environment. This allows to run `borgreport` after `borg` while reusing the environment.
- Options `--text-to` and `--html-to` to save the report in `text/plain` or  `text/html` format
- Option `--check-options` to supply raw `borg check` options, when `--check` is enabled.

### Changed

- Replaced the tmpfiles.d configuration with systemd unit directives to manage the config and state directories.
- When called without `--env-inherit` and `--env-dir` but a `BORG_REPO` environment variable is provided, the repository name is set to the final component of the `BORG_REPO` path. This is a convenience feature. It is recommended to use `--env-inherit` to name the repository explicitly or to use a `--env-dir`.

### Removed

- The options `--file-to` and `--file-format` are removed and replaced by individual flags: `--text-to`, `--html-to`.

## [0.2.0](https://github.com/bbx0/borgreport/compare/v0.1.0...v0.2.0) - 2024-10-13

### Added

- Support to format the report in HTML
- Option `--file-format` to choose the output file format

### Changed

- Use `--bypass-lock` for the `borg info` command
- Send Emails as multipart with `text/plain` and `text/html`

## [0.1.0](https://github.com/bbx0/borgreport/releases/tag/v0.1.0) - 2024-10-02

### Added

- Summarize status of BorgBackup repositories with statistics, warnings and error messages.
- Perform simple sanity checks
  - Warn about empty backup sources or repositories
  - Warn if the age of the last backup exceeds a threshold (24 hours by default)
- Send reports via Email
- Allow to run `borg check` as part of the report.
- Integrate with systemd as service and timer
