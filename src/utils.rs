// SPDX-FileCopyrightText: 2024 Philipp Micheel <bbx0+borgreport@bitdevs.de>
// SPDX-License-Identifier: GPL-3.0-or-later

use anyhow::{Context, Error, Result, bail};
use email_address::EmailAddress;
use std::{io::Write, str::FromStr};

/// carriage return (CR) character
const CR: char = '\r';
/// line feed (LF) character
const LF: char = '\n';
/// carriage return (CR) + line feed (LF) pair
const CRLF: &str = "\r\n";
/// sendmail executable
const SENDMAIL: &str = "sendmail";

/// Create a random boundary string
fn random_boundary() -> String {
    use std::hash::BuildHasher;
    let hb = std::hash::RandomState::new();
    format!(
        "{:x}{:x}{:x}",
        hb.hash_one("cmVzcGVjdCBvdGhlciBwZW9wbGUncyBib3VuZGFyaWVz"),
        hb.hash_one(std::time::SystemTime::now()),
        hb.hash_one(std::process::id())
    )
}

/// A simple `sendmail` wrapper expecting the body in plain text and html format
pub fn send_mail(
    to: &EmailAddress,
    from: Option<&EmailAddress>,
    subject: &str,
    plain: &str,
    html: &str,
) -> Result<()> {
    // MIME multipart boundary (must be unique)
    let boundary = random_boundary();
    if plain.contains(&boundary) || html.contains(&boundary) {
        bail!(
            "Email cannot be sent! The report must not contain string {boundary} used as multipart boundary."
        )
    }

    // Current timestamp in RFC 2822 format (constructed to not panic on error)
    let now = jiff::fmt::rfc2822::to_string(&jiff::ZonedDateTime::try_from(
        std::time::SystemTime::now(),
    )?)?;

    // The message must contain a from address
    // Prepare a default {username}@{hostname} sender address with fallback to CARGO_PKG_NAME@localhost
    let message_from = from.cloned().unwrap_or_else(|| {
        if let (Ok(username), Ok(hostname)) = (whoami::username(), whoami::hostname())
            && let Ok(from) = EmailAddress::from_str(format!("{username}@{hostname}").as_str())
        {
            from
        } else {
            EmailAddress::new_unchecked(format!("{}@localhost", env!("CARGO_PKG_NAME")))
        }
    });

    // Lines must end with CRLF to comply with RFC 2822
    let message = format!(
        "\
From: {message_from}{CR}
To: {to}{CR}
Subject: {subject}{CR}
MIME-Version: 1.0{CR}
Date: {now}{CR}
Content-Type: multipart/alternative;{CR}
 boundary={boundary}{CR}
{CR}
--{boundary}{CR}
Content-Type: text/plain; charset=utf-8{CR}
Content-Transfer-Encoding: quoted-printable{CR}
{CR}
{}{CR}
{CR}
--{boundary}{CR}
Content-Type: text/html; charset=utf-8{CR}
Content-Transfer-Encoding: quoted-printable{CR}
{CR}
{}{CR}
{CR}
--{boundary}--{CR}
",
        quoted_printable::encode_to_str(plain.replace(LF, CRLF)),
        quoted_printable::encode_to_str(html.replace(LF, CRLF))
    );

    // call sendmail in form of: echo message | sendmail [-f <from@sender>] -- <to@receiver>
    let (stderr_rx, stderr_tx) = std::io::pipe()?;
    let mut child = std::process::Command::new(SENDMAIL)
        // the from address in the envelope is optional
        .args(from.map_or_else(std::vec::Vec::new, |from| vec!["-f", from.as_str()]))
        // the to address is mandatory
        .args(["--", to.as_str()])
        .stdin(std::process::Stdio::piped())
        .stdout(stderr_tx.try_clone()?)
        .stderr(stderr_tx)
        .spawn()
        .with_context(|| format!("Failed to execute `{SENDMAIL}`"))?;

    // Write after the spawn to avoid a deadlock on a full pipe; dropping `stdin` signals EOF
    let written = {
        let mut stdin = child
            .stdin
            .take()
            .with_context(|| format!("stdin of `{SENDMAIL}` is not piped"))?;
        stdin.write_all(message.as_bytes())
    };

    // Read blocking until `sendmail` exits (EOF). Reading after the wait can deadlock on a full pipe.
    let output = std::io::read_to_string(stderr_rx)?;

    // Prefer sendmail's own error; a write error (e.g. broken pipe) on success means truncation
    let status = child.wait()?;
    if !status.success() {
        if output.trim().is_empty() {
            bail!("`{SENDMAIL}` failed ({status})");
        }
        bail!(output);
    }
    written.with_context(|| format!("Failed to pipe the message to `{SENDMAIL}`"))?;

    Ok(())
}

/// Find the first typed byte value in a string (e.g. "Some text 3.4 kB")
pub fn first_typed_bytes(input: &str) -> Option<u64> {
    // Find the first float value and try to parse it with the next word as an SI unit
    let mut words = input.split_whitespace().peekable();
    while let (Some(value), Some(unit)) = (words.next(), words.peek()) {
        if let Ok(Ok(value)) = value
            .parse::<f64>()
            .map(|value| format!("{value}{unit}").parse::<typed_bytesize::ByteSizeSi>())
        {
            return Some(value.into());
        }
    }
    None
}

/// Returns a value with square brackets "\[`value`\]" or a default value without any.
pub fn with_brackets_or<S>(glob: Option<&str>, default: S) -> String
where
    S: Into<String>,
{
    glob.map_or_else(|| default.into(), |glob| format!("[{glob}]"))
}

/// Extension trait to collect an `Error` from a `Result`
pub trait ResultCollectErr<T> {
    fn ok_collect_err(self, errors: &mut Vec<Error>) -> Option<T>;
}
impl<T> ResultCollectErr<T> for Result<T> {
    /// Converts from `Result<T, E>` to `Option<T>` while pushing the error into the collection `errors`.
    fn ok_collect_err(self, errors: &mut Vec<Error>) -> Option<T> {
        match self {
            Ok(v) => Some(v),
            Err(e) => {
                errors.push(e);
                None
            }
        }
    }
}
