<!-- SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de> -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# borgreport <!-- omit from toc -->

[![archlinux user repository](https://img.shields.io/badge/AUR-blue?logo=archlinux&logoColor=white)](https://aur.archlinux.org/packages/borgreport)
[![crates.io](https://img.shields.io/badge/crates.io-darkorange?logo=rust&logoColor=white)](https://crates.io/crates/borgreport)
[![GitHub](https://img.shields.io/badge/GitHub-black?logo=github&logoColor=white)](https://github.com/bbx0/borgreport)
[![standard-readme compliant](https://img.shields.io/badge/readme%20style-standard-brightgreen.svg)](https://github.com/RichardLitt/standard-readme)
[![REUSE Compliance](https://img.shields.io/reuse/compliance/github.com%2Fbbx0%2Fborgreport?label=REUSE&color=brightgreen)](https://api.reuse.software/info/github.com/bbx0/borgreport)

Monitor BorgBackup: health checks, mailed reports and metrics

Query [BorgBackup](https://borgbackup.readthedocs.io/en/stable/) for any number of repositories:

- **Report** the last archive, size and duration per repository as text, HTML or per mail
- **Warn** about empty repositories, empty backups and backups older than 24 hours
- **Export** [OpenMetrics](https://github.com/prometheus/OpenMetrics/blob/main/specification/OpenMetrics.md) for Prometheus (optional)
- **Check** and **compact** repositories with `borg check` and `borg compact` (optional)

```text
=== Warnings ===

 * web1: Last backup archive contains no data. Archive 2026-12-29T17:30:42 is empty.

=== Summary ===

| Repository | Hostname | Last archive            | Start      | Duration | Source | Δ Archive | ∑ Repository |
|------------|----------|-------------------------|------------|----------|--------|-----------|--------------|
| media      | host1    | etc-2026-12-29T17:30:42 | 2026-12-29 |   16.3ms |  1.3kB |       91B |        1.7kB |
| media      | host1    | srv-2026-12-29T17:30:42 | 2026-12-29 |   16.6ms |    4kB |      101B |        1.7kB |
| web1       | host1    | 2026-12-29T17:30:42     | 2026-12-29 |   16.4ms |     0B |        0B |         716B |
| web2       | host1    | 2026-12-29T17:30:43     | 2026-12-29 |   16.8ms |  1.3kB |       91B |         844B |
```

See the [full example](#example) with errors, `borg check` results and metrics.

## Table of Contents <!-- omit from toc -->

- [Install](#install)
  - [Dependencies](#dependencies)
- [Usage](#usage)
  - [Quick start](#quick-start)
  - [All repositories in one report](#all-repositories-in-one-report)
  - [Run daily with systemd](#run-daily-with-systemd)
  - [CLI](#cli)
- [Configuration](#configuration)
- [Example](#example)
- [Acknowledgements](#acknowledgements)
- [Contributing](#contributing)
- [License](#license)

## Install

Arch Linux users can install `borgreport` from the [AUR](https://aur.archlinux.org/packages/borgreport). Otherwise, download the file for your system from [Releases](https://github.com/bbx0/borgreport/releases/latest) and run the matching line:

```bash
sudo apt install ./borgreport_*.deb     # Debian, Ubuntu
sudo dnf install ./borgreport-*.rpm     # Fedora, RHEL (use zypper for OpenSUSE and SLES)
```

On other Linux systems, download and install the pre-compiled archive `.tar.gz` for your system architecture:

```bash
tar -xzf borgreport-*.tar.gz
sudo make -C borgreport-*/ install
```

On macOS, extract the `.tar.gz` file and copy `borgreport` to `/usr/local/bin/`.

Or use cargo: `cargo binstall borgreport` (binary) or `cargo install borgreport` (from source).

### Dependencies

- [BorgBackup](https://borgbackup.readthedocs.io/en/stable/installation.html) (`borg`) 1.x. Version 1.2 or later is recommended and required for `--compact`.
- A `sendmail` compatible mail transfer agent, only for `--mail-to` (optional)

## Usage

### Quick start

*borgreport* uses the same [BORG_* variables](https://borgbackup.readthedocs.io/en/stable/usage/general.html#environment-variables) as `borg`. If they are set, just run it:

```bash
export BORG_REPO=/mnt/borg/repos/myrepo
export BORG_PASSPHRASE=Secure

borgreport
```

The report is printed to your terminal and named after the last part of `BORG_REPO` (here `myrepo`). Use `--env-inherit <REPOSITORY>` to choose a different name.

Tip: add `borgreport --metrics-to borg.metrics` to your backup script right after `borg create`.

### All repositories in one report

1. Create one `*.env` file per repository with its `BORG_*` variables. The filename becomes the repository name in the report.

   ```bash
   $ mkdir --mode=700 repos
   $ cat repos/myrepo.env
   BORG_REPO=/mnt/borg/repos/myrepo
   BORG_PASSPHRASE='Secure'
   ```

2. Point *borgreport* at the directory:

   ```bash
   borgreport --env-dir repos

   # Also run `borg check`
   borgreport --env-dir repos --check

   # Send the report per mail (needs a working `sendmail`)
   borgreport --env-dir repos --mail-to admin@example.com

   # Write the metrics to a file and still print the report
   borgreport --env-dir repos --metrics-to borg.metrics --text-to=-
   ```

### Run daily with systemd

The packages add a [systemd service and timer](assets/systemd/). You can use them in system or user scope. To set up the system service, provide your `*.env` files in the config directory and enable the timer:

```bash
sudo install -d -m 700 /etc/borgreport/repos
sudo nano /etc/borgreport/repos/myrepo.env
sudo systemctl enable --now borgreport.timer

# Optional: create a report now and show it
sudo systemctl start borgreport.service
sudo journalctl -u borgreport.service
```

The report runs daily at about 14:05 and is written to the journal. To run as your own user instead, use the paths and commands from the right column:

|                 | System                                         | User                                             |
|-----------------|------------------------------------------------|--------------------------------------------------|
| `*.env` files   | `/etc/borgreport/repos/`                       | `~/.config/borgreport/repos/`                    |
| Enable          | `sudo systemctl enable --now borgreport.timer` | `systemctl --user enable --now borgreport.timer` |
| Metrics file    | `/var/lib/borgreport/metrics`                  | `~/.local/state/borgreport/metrics`              |
| Edit settings   | `sudo systemctl edit borgreport.service`       | `systemctl --user edit borgreport.service`       |
| Edit schedule   | `sudo systemctl edit borgreport.timer`         | `systemctl --user edit borgreport.timer`         |

For example, add these lines in the settings editor to get the report per mail:

```ini
[Service]
Environment=BORGREPORT_MAIL_TO=admin@example.com
```

### CLI

```text
$ borgreport -h
Monitor BorgBackup: health checks, mailed reports and metrics

Usage: borgreport [OPTIONS]

Options:
      --env-dir <PATH>            Read repositories from the *.env files in <PATH>
      --env-inherit <REPOSITORY>  Read one repository from the current BORG_* variables and name it <REPOSITORY>
      --text-to <FILE>            Write the text report to <FILE> (- for stdout)
      --html-to <FILE>            Write the HTML report to <FILE>
      --metrics-to <FILE>         Write OpenMetrics to <FILE>
      --mail-to <ADDR>            Send the report to <ADDR> via `sendmail`
      --mail-from <ADDR>          Send the report from <ADDR> (default: user@host)
      --no-progress               Hide progress updates
  -h, --help                      Print help (see more with '--help')
  -V, --version                   Print version

Override repository options:
      --glob-archives <GLOB>    Only report archives matching <GLOB>, e.g. "etc-* srv-*"
      --check[=<true|false>]    Run `borg check`
      --check-options <OPTS>    Pass <OPTS> to `borg check`
      --compact[=<true|false>]  Run `borg compact`
      --compact-options <OPTS>  Pass <OPTS> to `borg compact`
      --borg-binary <FILE>      Use the `borg` binary at <FILE>
      --max-age-hours <HOURS>   Warn when the last backup is older than <HOURS> (default: 24)
```

See `borgreport --help` or the [man page](assets/man/borgreport.1.adoc) (`man 1 borgreport`) for details.

## Configuration

Every [option](#cli) can also be set as an environment variable: `--max-age-hours` becomes `BORGREPORT_MAX_AGE_HOURS`.

The repository options (`--glob-archives`, `--check`, `--compact`, `--max-age-hours`, …) can be set per repository in its `*.env` file:

```bash
BORG_REPO=ssh://backup@host/./media
BORG_PASSPHRASE='Secure'
BORGREPORT_GLOB_ARCHIVES="etc-* srv-*"
BORGREPORT_CHECK=true
BORGREPORT_MAX_AGE_HOURS=48
```

If a setting is given in several places, the later one wins:

1. Environment variable
2. Repository `*.env` file
3. Command line option (applies to all repositories)

## Example

Output of `borgreport --env-dir repos --check --compact --metrics-to borg.metrics --text-to=-` with four repositories: `web1` has an empty backup, `data1` is corrupted and `media` holds two archive series.

<!-- markdownlint-disable-next-line MD033-->
<details open>
<!-- markdownlint-disable-next-line MD033-->
<summary>Text report</summary>

```text
==== Backup report (2026-12-29) ====

=== Errors ===

 * data1: Data integrity error: Segment entry checksum mismatch [segment 2, offset 8]
   Finished full repository check, errors found.

=== Warnings ===

 * web1: Last backup archive contains no data. Archive 2026-12-29T17:30:42 is empty.

=== Summary ===

| Repository | Hostname | Last archive            | Start      | Duration | Source | Δ Archive | ∑ Repository |
|------------|----------|-------------------------|------------|----------|--------|-----------|--------------|
| data1      | host1    | 2026-12-29T17:30:41     | 2026-12-29 |   17.4ms |  1.3kB |       91B |         847B |
| media      | host1    | etc-2026-12-29T17:30:42 | 2026-12-29 |   16.3ms |  1.3kB |       91B |        1.7kB |
| media      | host1    | srv-2026-12-29T17:30:42 | 2026-12-29 |   16.6ms |    4kB |      101B |        1.7kB |
| web1       | host1    | 2026-12-29T17:30:42     | 2026-12-29 |   16.4ms |     0B |        0B |         716B |
| web2       | host1    | 2026-12-29T17:30:43     | 2026-12-29 |   16.8ms |  1.3kB |       91B |         844B |

=== `borg check` result ===

| Repository | Archive                 | Duration | Okay |
|------------|-------------------------|----------|------|
| data1      | 2026-12-29T17:30:41     |   93.3ms |   no |
| media      | etc-2026-12-29T17:30:42 |  123.6ms |  yes |
| media      | srv-2026-12-29T17:30:42 |  118.5ms |  yes |
| web1       | 2026-12-29T17:30:42     |  117.9ms |  yes |
| web2       | 2026-12-29T17:30:43     |  119.7ms |  yes |

=== `borg compact` result ===

Repositories with errors or warnings are not compacted.

| Repository | Duration | Freed space |
|------------|----------|-------------|
| data1      |        - |           - |
| media      |   96.4ms |       1.7kB |
| web1       |        - |           - |
| web2       |   95.7ms |       1.1kB |

Generated Tue, 29 Dec 2026 18:30:44 +0100 (borgreport 0.3.0)
```

</details>

<!-- markdownlint-disable-next-line MD033-->
<details>
<!-- markdownlint-disable-next-line MD033-->
<summary>Metrics</summary>

```ini
# HELP borgreport borgreport metadata.
# TYPE borgreport info
borgreport_info{name="borgreport",version="0.3.0"} 1
# HELP borgreport_last_report_timestamp_seconds Unix time when the metrics were generated.
# TYPE borgreport_last_report_timestamp_seconds gauge
# UNIT borgreport_last_report_timestamp_seconds seconds
borgreport_last_report_timestamp_seconds 1798565444
# HELP borgreport_last_report_errors Number of errors in the report.
# TYPE borgreport_last_report_errors gauge
borgreport_last_report_errors 1
# HELP borgreport_last_report_warnings Number of warnings in the report.
# TYPE borgreport_last_report_warnings gauge
borgreport_last_report_warnings 1
# HELP borg_deduplicated_compressed_size_bytes Size of the backup repository in bytes (compressed and deduplicated)
# TYPE borg_deduplicated_compressed_size_bytes gauge
# UNIT borg_deduplicated_compressed_size_bytes bytes
borg_deduplicated_compressed_size_bytes{repository="media"} 1714
borg_deduplicated_compressed_size_bytes{repository="data1"} 847
borg_deduplicated_compressed_size_bytes{repository="web1"} 716
borg_deduplicated_compressed_size_bytes{repository="web2"} 844
# HELP borg_create_last_original_size_bytes Source size of the last backup archive in bytes
# TYPE borg_create_last_original_size_bytes gauge
# UNIT borg_create_last_original_size_bytes bytes
borg_create_last_original_size_bytes{repository="data1",hostname="host1",archive_glob=""} 1344
borg_create_last_original_size_bytes{repository="media",hostname="host1",archive_glob="etc-*"} 1344
borg_create_last_original_size_bytes{repository="web1",hostname="host1",archive_glob=""} 0
borg_create_last_original_size_bytes{repository="web2",hostname="host1",archive_glob=""} 1344
borg_create_last_original_size_bytes{repository="media",hostname="host1",archive_glob="srv-*"} 4000
# HELP borg_create_last_compressed_size_bytes Compressed size of the last backup archive in bytes (not deduplicated)
# TYPE borg_create_last_compressed_size_bytes gauge
# UNIT borg_create_last_compressed_size_bytes bytes
borg_create_last_compressed_size_bytes{repository="data1",hostname="host1",archive_glob=""} 91
borg_create_last_compressed_size_bytes{repository="media",hostname="host1",archive_glob="etc-*"} 91
borg_create_last_compressed_size_bytes{repository="web1",hostname="host1",archive_glob=""} 0
borg_create_last_compressed_size_bytes{repository="media",hostname="host1",archive_glob="srv-*"} 101
borg_create_last_compressed_size_bytes{repository="web2",hostname="host1",archive_glob=""} 91
# HELP borg_create_last_deduplicated_compressed_size_bytes Deduplicated and compressed size of the last backup archive in bytes
# TYPE borg_create_last_deduplicated_compressed_size_bytes gauge
# UNIT borg_create_last_deduplicated_compressed_size_bytes bytes
borg_create_last_deduplicated_compressed_size_bytes{repository="media",hostname="host1",archive_glob="etc-*"} 91
borg_create_last_deduplicated_compressed_size_bytes{repository="web2",hostname="host1",archive_glob=""} 91
borg_create_last_deduplicated_compressed_size_bytes{repository="web1",hostname="host1",archive_glob=""} 0
borg_create_last_deduplicated_compressed_size_bytes{repository="data1",hostname="host1",archive_glob=""} 91
borg_create_last_deduplicated_compressed_size_bytes{repository="media",hostname="host1",archive_glob="srv-*"} 101
# HELP borg_create_last_start_timestamp_seconds Unix time when the last backup was started
# TYPE borg_create_last_start_timestamp_seconds gauge
# UNIT borg_create_last_start_timestamp_seconds seconds
borg_create_last_start_timestamp_seconds{repository="web2",hostname="host1",archive_glob=""} 1798565443
borg_create_last_start_timestamp_seconds{repository="data1",hostname="host1",archive_glob=""} 1798565441
borg_create_last_start_timestamp_seconds{repository="media",hostname="host1",archive_glob="etc-*"} 1798565442
borg_create_last_start_timestamp_seconds{repository="media",hostname="host1",archive_glob="srv-*"} 1798565442
borg_create_last_start_timestamp_seconds{repository="web1",hostname="host1",archive_glob=""} 1798565442
# HELP borg_create_last_duration_seconds Duration of the last backup in seconds
# TYPE borg_create_last_duration_seconds gauge
# UNIT borg_create_last_duration_seconds seconds
borg_create_last_duration_seconds{repository="media",hostname="host1",archive_glob="etc-*"} 1
borg_create_last_duration_seconds{repository="web1",hostname="host1",archive_glob=""} 1
borg_create_last_duration_seconds{repository="web2",hostname="host1",archive_glob=""} 1
borg_create_last_duration_seconds{repository="data1",hostname="host1",archive_glob=""} 1
borg_create_last_duration_seconds{repository="media",hostname="host1",archive_glob="srv-*"} 1
# HELP borg_create_last_files Number of files in the last archive
# TYPE borg_create_last_files gauge
borg_create_last_files{repository="data1",hostname="host1",archive_glob=""} 1
borg_create_last_files{repository="web1",hostname="host1",archive_glob=""} 1
borg_create_last_files{repository="media",hostname="host1",archive_glob="srv-*"} 1
borg_create_last_files{repository="media",hostname="host1",archive_glob="etc-*"} 1
borg_create_last_files{repository="web2",hostname="host1",archive_glob=""} 1
# HELP borg_check_last_duration_seconds Duration of the check of the last archive in seconds
# TYPE borg_check_last_duration_seconds gauge
# UNIT borg_check_last_duration_seconds seconds
borg_check_last_duration_seconds{repository="media",archive_glob="srv-*"} 1
borg_check_last_duration_seconds{repository="media",archive_glob="etc-*"} 1
borg_check_last_duration_seconds{repository="web1",archive_glob=""} 1
borg_check_last_duration_seconds{repository="data1",archive_glob=""} 1
borg_check_last_duration_seconds{repository="web2",archive_glob=""} 1
# HELP borg_check_last_success_boolean True (1) if the check of the last archive was successful
# TYPE borg_check_last_success_boolean gauge
# UNIT borg_check_last_success_boolean boolean
borg_check_last_success_boolean{repository="web1",archive_glob=""} 1
borg_check_last_success_boolean{repository="media",archive_glob="etc-*"} 1
borg_check_last_success_boolean{repository="web2",archive_glob=""} 1
borg_check_last_success_boolean{repository="media",archive_glob="srv-*"} 1
borg_check_last_success_boolean{repository="data1",archive_glob=""} 0
# HELP borg_compact_duration_seconds Duration of running borg compact in seconds
# TYPE borg_compact_duration_seconds gauge
# UNIT borg_compact_duration_seconds seconds
borg_compact_duration_seconds{repository="web2"} 1
borg_compact_duration_seconds{repository="media"} 1
# HELP borg_compact_freed_size_bytes Size of the freed space in bytes
# TYPE borg_compact_freed_size_bytes gauge
# UNIT borg_compact_freed_size_bytes bytes
borg_compact_freed_size_bytes{repository="media"} 1740
borg_compact_freed_size_bytes{repository="web2"} 1100
# EOF
```

</details>

## Acknowledgements

- [BorgBackup](https://github.com/borgbackup/borg) the deduplicating archiver with compression and authenticated encryption.
- *borgreport* is inspired by the status report feature of [rsbackup](https://github.com/ewxrjk/rsbackup).

## Contributing

Please [open an issue](https://github.com/bbx0/borgreport/issues/new) at GitHub for questions and bug reports.

## License

Copyright © 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>

*borgreport* is distributed under the [GNU General Public License v3.0 or later](LICENSES/GPL-3.0-or-later.txt) and conforms to the [REUSE Specification](https://reuse.software/spec/).

The *borgreport* source code does not bundle any third-party libraries, but third-party libraries are statically linked into the binary distribution. See [LICENSE-THIRD-PARTY.md](LICENSE-THIRD-PARTY.md) for details.
