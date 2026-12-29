// SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
// SPDX-License-Identifier: GPL-3.0-or-later

//! Produce the example output used in the README in folder target/tmp/readme_example.

#[allow(dead_code)]
mod common;
use common::*;
use std::{fs, path::Path};

/// Create an env file for the repository
fn create_env(repo: &str, extra: &str) {
    let mut env = format!("BORG_REPO={repo}\n{extra}\n");
    for (key, value) in DEFAULT_ENV {
        env.push_str(&format!("{key}={value}\n"));
    }
    fs::write(format!("repos/{repo}.env"), env).unwrap();
}

/// Not a real test: generate the text report and the metrics for the README.
/// - readme_example/report.txt
/// - readme_example/borg.metrics
///
/// This changes the working directory. Do not add another test into this module.
#[test]
#[ignore = "only generates the example output for the README."]
fn readme_example() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("readme_example");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("repos")).unwrap();
    std::env::set_current_dir(&dir).unwrap();

    init::faulty_archive("data1", "{utcnow}");
    create_env("data1", "");

    init::two_archives("media", "etc-{utcnow}", "srv-{utcnow}");
    create_env("media", r#"BORGREPORT_GLOB_ARCHIVES="etc-* srv-*""#);

    init::one_archive_empty("web1", "{utcnow}");
    create_env("web1", "");

    init::one_archive("web2", "{utcnow}");
    create_env("web2", "");

    cargo_bin()
        .env_clear()
        .args(["--env-dir", "repos", "--check", "--compact"])
        .args(["--metrics-to", "borg.metrics", "--text-to", "report.txt"])
        .assert()
        .success();

    // Omit the object IDs from `borg check` for brevity
    let report: String = fs::read_to_string("report.txt")
        .unwrap()
        .split_inclusive('\n')
        .filter(|line| !line.starts_with("   ID: "))
        .filter(|line| !line.contains("object"))
        .collect();
    fs::write("report.txt", &report).unwrap();

    // Fail if the example does not show the intended errors
    assert!(report.contains("data1: Data integrity error: Segment entry checksum mismatch"));
    assert!(report.contains("web1: Last backup archive contains no data"));
}
