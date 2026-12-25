//! Keep protocol diagnostics useful without persisting untrusted payloads.

use std::borrow::Cow;

/// Protocol errors can embed JIDs, nodes, credentials and message contents.
/// Record only recognized failure categories, including in verbose logs.
///
/// Nothing from `message` is copied into the summary except an HTTP status,
/// which is rebuilt from its three digits: every other word is chosen here.
pub fn protocol_summary(message: &str) -> Cow<'static, str> {
    if message.contains("signature-mismatch") {
        "pairing signature verification failed".into()
    } else if message.contains("rate-overlimit") {
        "WhatsApp rate limit reached".into()
    } else if let Some(summary) = connect_summary(&message.to_ascii_lowercase()) {
        summary
    } else if let Some(summary) = snapshot_summary(message) {
        summary.into()
    } else if let Some(summary) = app_state_summary(message) {
        summary
    } else if let Some(summary) = decrypt_summary(message) {
        summary.into()
    } else if let Some(summary) = mlow_summary(message) {
        summary
    } else {
        "protocol diagnostic (private details omitted)".into()
    }
}

/// The counts of an app-state snapshot whose MAC did not match: the
/// collection's name, how many records it held and how many the check folded.
/// The MACs and the hash on the same line are keyed material and stay out.
fn snapshot_summary(message: &str) -> Option<String> {
    let rest = message.strip_prefix("Snapshot ")?;
    let (collection, rest) = rest.split_once(' ')?;
    if !rest.contains("MAC mismatch")
        || collection.is_empty()
        || !collection
            .chars()
            .all(|c| c.is_ascii_lowercase() || c == '_')
    {
        return None;
    }
    let number_before = |text: &str, marker: &str| -> Option<u32> {
        let head = text.split_once(marker)?.0;
        head.rsplit(' ').next()?.parse().ok()
    };
    let number_after = |text: &str, marker: &str| -> Option<u32> {
        let tail = text.split_once(marker)?.1;
        tail.split(|c: char| !c.is_ascii_digit())
            .next()?
            .parse()
            .ok()
    };
    let mut summary = format!("app-state snapshot of {collection}: MAC mismatch");
    if let Some(records) = number_before(rest, " records") {
        summary.push_str(&format!(", {records} records"));
    }
    if let Some(folded) = number_after(rest, "the fold folded ") {
        summary.push_str(&format!(", {folded} folded"));
    }
    if let Some(unkeyed) = number_after(rest, "records (") {
        summary.push_str(&format!(", {unkeyed} without an index"));
    }
    summary.push_str(if rest.contains("key decodes its own record") {
        ", the key decodes its own record"
    } else if rest.contains("key failed on its own record") {
        ", the key fails on its own record"
    } else {
        ""
    });
    Some(summary)
}

/// Preserve only an allowlisted collection name and a fixed recovery stage.
/// The upstream lines may also carry account data or key-derived MACs.
fn app_state_summary(message: &str) -> Option<Cow<'static, str>> {
    for (wire, kind) in [
        ("regular_low", "RegularLow"),
        ("regular_high", "RegularHigh"),
        ("regular", "Regular"),
        ("critical_block", "CriticalBlock"),
        ("critical_unblock_low", "CriticalUnblockLow"),
    ] {
        let snapshot = message.starts_with(&format!("Snapshot {wire} v"));
        let stage = if snapshot && message.contains(" MAC mismatch over ") {
            "snapshot MAC mismatch"
        } else if snapshot && message.contains(" carries no MAC; refusing it rather than accepting unverified records") {
            "snapshot MAC missing"
        } else if snapshot && message.contains(" carries no key id; refusing it rather than accepting unverified records") {
            "snapshot key id missing"
        } else if message.starts_with(&format!("Asking the primary device to send back {kind}:")) {
            "recovery request attempted"
        } else if message.starts_with(&format!("Could not ask the primary to rebuild {kind}:")) {
            "recovery request failed"
        } else if message.starts_with(&format!("Recovered the {wire} collection from the primary device:")) {
            "recovery reply applied by library"
        } else if message.starts_with(&format!("Failed to apply the snapshot recovery for {wire}:")) {
            "recovery apply failed"
        } else if message.starts_with(&format!("Discarding the primary's {kind} at v"))
            && message.contains(": this side already holds v")
        {
            "recovery reply stale"
        } else if wire == "critical_block"
            && message.starts_with("Not asking the primary to rebuild CriticalBlock: the block list is not recovered this way")
        {
            "peer recovery unsupported"
        } else if message.starts_with(&format!("Not asking the primary to rebuild {kind}: the account has peer snapshot recovery turned off")) {
            "peer recovery disabled"
        } else {
            continue;
        };
        return Some(format!("app-state {wire} {stage}").into());
    }
    None
}

/// Names why a message could not be opened, and whether another copy was asked
/// for. The library's lines carry ids and message references, so only the
/// fixed phrase in each is matched and nothing of the line is kept.
fn decrypt_summary(message: &str) -> Option<&'static str> {
    [
        (
            "MAC verification failed",
            "could not decrypt a message (MAC mismatch)",
        ),
        (
            "Received message from untrusted identity: ",
            "a sender's security key changed",
        ),
        (
            "No session found for ",
            "could not decrypt a message (no session)",
        ),
        (
            " due to InvalidPreKeyId",
            "could not decrypt a message (unknown prekey)",
        ),
        (
            "Companion prekey message with an unverifiable ADV identity",
            "could not verify a sender's linked device",
        ),
        (
            "High retry count (",
            "a message still cannot be decrypted after several retries",
        ),
        (
            "Failed to send retry receipt for message ",
            "could not ask the sender for a message again",
        ),
        (
            "Sending PDO placeholder resend request for message ",
            "asked the phone for a message that could not be decrypted",
        ),
        (
            "Failed to send PDO request for message ",
            "could not ask the phone for a message",
        ),
        (
            "PDO response WebMessageInfo missing message content",
            "the phone answered without the message",
        ),
        (
            "Dispatching PDO-recovered message ",
            "the phone sent a message that could not be decrypted",
        ),
        (
            "Key bundle present but rejected for ",
            "a device's new keys were rejected; message not sent again",
        ),
    ]
    .into_iter()
    .find(|(phrase, _)| message.contains(phrase))
    .map(|(_, summary)| summary)
}

/// Names what the peer's voice codec changed to when the MLow decoder starts dropping its frames:
/// the frame's count, which of the decoder's three limits it broke, the value, and its TOC byte.
/// The peer's audio is silent from there on, and that dimension is what an upstream report needs.
fn mlow_summary(message: &str) -> Option<Cow<'static, str>> {
    let rest = message.strip_prefix("mlow: dropping out-of-operating-point frame #")?;
    let (count, rest) = leading_number(rest)?;
    let rest = rest.strip_prefix(" (")?;
    let (dimension, rest) = ["rate", "low_rate", "frame_ms"]
        .into_iter()
        .find_map(|name| Some((name, rest.strip_prefix(name)?.strip_prefix('=')?)))?;
    let (value, rest) = leading_number(rest)?;
    // Exactly two hex digits closing the parenthesis, or the line is not the one recognised.
    let rest = rest.strip_prefix(", TOC 0x")?;
    let (toc, rest) = (rest.get(..2)?, rest.get(2..)?);
    if !toc.bytes().all(|byte| byte.is_ascii_hexdigit()) || !rest.starts_with(')') {
        return None;
    }
    let toc = u8::from_str_radix(toc, 16).ok()?;
    Some(
        format!(
            "MLow frame #{count} dropped outside the decoder's operating point \
             ({dimension}={value}, TOC 0x{toc:02x}); the peer's audio is silent while this lasts"
        )
        .into(),
    )
}

/// The decimal number `text` starts with, rebuilt from its digits, and what
/// follows it.
fn leading_number(text: &str) -> Option<(u64, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(text.len());
    Some((text[..end].parse().ok()?, &text[end..]))
}

/// Names why a connection attempt failed, from the phrases whatsapp-rust and
/// [`crate::transport`] put in the error chain (`Failed to connect: {err:#}`).
///
/// A fresh install must first fetch the WhatsApp Web version, so a device that
/// cannot reach web.whatsapp.com stays at "Connecting" (crmne/zapfast#271).
fn connect_summary(lower: &str) -> Option<Cow<'static, str>> {
    if lower.contains("version fetch timed out") {
        return Some("timed out fetching the WhatsApp Web version".into());
    }
    if lower.contains("failed to resolve app version")
        || lower.contains("failed to fetch latest whatsapp version")
    {
        let cause: Cow<'static, str> = if let Some(status) = status_after(lower, "returned status ")
        {
            format!("HTTP status {status}").into()
        } else if lower.contains("could not find '")
            || lower.contains("could not decode the response body")
        {
            "unparsable response".into()
        } else {
            network_cause(lower).unwrap_or("request failed").into()
        };
        return Some(format!("could not fetch the WhatsApp Web version ({cause})").into());
    }
    for (stage, summary) in [
        ("transport connect", "timed out connecting to WhatsApp"),
        ("socket wait", "timed out waiting for the WhatsApp socket"),
        (
            "connection wait",
            "timed out waiting for WhatsApp to finish connecting",
        ),
    ] {
        if lower.contains(&format!("{stage} timed out after")) {
            return Some(summary.into());
        }
    }
    if lower.contains("timed out waiting for handshake response") {
        return Some("timed out waiting for the WhatsApp handshake".into());
    }
    if !(lower.contains("failed to open transport") || lower.contains("transport error:")) {
        return None;
    }
    Some(
        if lower.contains("tls to ") || lower.contains("tls through ") {
            if lower.contains("certificate") {
                "TLS connection to WhatsApp failed (certificate rejected)".into()
            } else {
                "TLS connection to WhatsApp failed".into()
            }
        } else if lower.contains("websocket connect ") {
            match status_after(lower, "got status code ") {
                Some(status) => {
                    format!("WebSocket connect to WhatsApp failed (HTTP status {status})").into()
                }
                None => "WebSocket connect to WhatsApp failed".into(),
            }
        } else if lower.contains("could not resolve ") || lower.contains("resolved to no address") {
            "could not resolve WhatsApp's address".into()
        } else if lower.contains("could not reach ") {
            "could not reach WhatsApp's servers".into()
        } else if lower.contains("proxy") {
            "could not connect through the proxy".into()
        } else {
            "could not open a connection to WhatsApp".into()
        },
    )
}

/// Why an HTTP request never got an answer, from ureq's error text.
fn network_cause(lower: &str) -> Option<&'static str> {
    if lower.contains("rustls:") || lower.contains("native-tls:") || lower.contains("certificate") {
        Some("TLS failure")
    } else if lower.contains("timeout:") || lower.contains("timed out") {
        Some("timed out")
    } else if lower.contains("host not found") {
        Some("host not found")
    } else if lower.contains("connect proxy failed") {
        Some("proxy failed")
    } else if lower.contains("connection failed") || lower.contains("io:") {
        Some("connection failed")
    } else {
        None
    }
}

/// The HTTP status right after `marker`: exactly three digits, then no more.
fn status_after(lower: &str, marker: &str) -> Option<u16> {
    let rest = &lower[lower.find(marker)? + marker.len()..];
    let digits = rest.get(..3)?;
    if !digits.bytes().all(|byte| byte.is_ascii_digit())
        || rest[3..].starts_with(|c: char| c.is_ascii_alphanumeric())
    {
        return None;
    }
    let status: u16 = digits.parse().ok()?;
    (100..600).contains(&status).then_some(status)
}

pub fn is_protocol_target(target: &str) -> bool {
    let module = target.split("::").next().unwrap_or_default();
    module == "whatsapp_rust"
        || module.starts_with("whatsapp_rust_")
        || module == "wacore"
        || module.starts_with("wacore_")
        || module == "waproto"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_decrypt_failure_names_its_kind_and_nothing_else() {
        for (message, summary) in [
            (
                "MAC verification failed",
                "could not decrypt a message (MAC mismatch)",
            ),
            (
                "[msg:3EB0PRIVATE] No session found for msg message from 15550002222@s.whatsapp.net. \
                 Sending retry receipt to request session establishment.",
                "could not decrypt a message (no session)",
            ),
            (
                "[msg:3EB0PRIVATE] Decryption failed for pkmsg message from 100000000001@lid \
                 due to InvalidPreKeyId. ",
                "could not decrypt a message (unknown prekey)",
            ),
            (
                "Sending PDO placeholder resend request for message 3EB0PRIVATE from \
                 100000000001@lid in 100000000001@lid to 15550001111@s.whatsapp.net",
                "asked the phone for a message that could not be decrypted",
            ),
            (
                "Dispatching PDO-recovered message 3EB0PRIVATE from 100000000001@lid via phone \
                 (request_id=PRIVATE)",
                "the phone sent a message that could not be decrypted",
            ),
        ] {
            assert_eq!(protocol_summary(message), summary);
        }
    }

    #[test]
    fn an_mlow_frame_outside_the_operating_point_keeps_only_what_names_it() {
        let message = "mlow: dropping out-of-operating-point frame #100 (low_rate=1, TOC 0x5c); \
                       the decoder runs 16kHz / low_rate=0 / 20-120ms";
        assert_eq!(
            protocol_summary(message),
            "MLow frame #100 dropped outside the decoder's operating point (low_rate=1, \
             TOC 0x5c); the peer's audio is silent while this lasts"
        );
        for unknown in [
            "mlow: dropping out-of-operating-point frame #1 (jid=12345, TOC 0x5c)",
            "mlow: dropping out-of-operating-point frame #1 (rate=abc, TOC 0x5c)",
            "mlow: dropping out-of-operating-point frame #1 (rate=32, TOC 0xzz)",
            "mlow: dropping out-of-operating-point frame #1 (rate=32, TOC 0x5c0)",
            "mlow: dropping out-of-operating-point frame #1 (rate=32, TOC 0x5c",
            "mlow: dropping out-of-operating-point frame #1 (rate=32, TOC 0x+5)",
        ] {
            assert_eq!(
                protocol_summary(unknown),
                "protocol diagnostic (private details omitted)",
                "{unknown}"
            );
        }
    }

    const SW: &str = "https://web.whatsapp.com/sw.js";

    /// `error!("Failed to connect: {connect_err:#}. Will retry...")` around a
    /// `ConnectError::Version` whose chain the fetch built.
    fn version_failure(cause: &str) -> String {
        format!(
            "Failed to connect: failed to resolve app version: \
             Failed to fetch latest WhatsApp version: {cause}. Will retry..."
        )
    }

    fn transport_failure(cause: &str) -> String {
        format!("Failed to connect: failed to open transport: {cause}. Will retry...")
    }

    #[test]
    fn protocol_errors_never_repeat_their_private_details() {
        for detail in [
            "fixture message",
            "123456789@s.whatsapp.net",
            "123456789012345@lid",
            "qr: fixture-secret",
        ] {
            for prefix in [
                "",
                "signature-mismatch ",
                "rate-overlimit ",
                "Failed to connect: failed to resolve app version: ",
                "Failed to connect: failed to resolve app version: returned status ",
                "Failed to connect: failed to open transport: TLS to ",
                "Failed to connect: failed to open transport: WebSocket connect ",
                "Failed to connect: failed to open transport: got status code ",
                "Failed to connect: transport connect timed out after 20s ",
            ] {
                let summary = protocol_summary(&format!("{prefix}{detail}"));
                assert!(!summary.contains(detail), "{summary}");
                assert!(!summary.contains("123"), "{summary}");
            }
        }
        assert!(is_protocol_target("whatsapp_rust::pair"));
        assert!(is_protocol_target("wacore::appstate"));
        assert!(is_protocol_target("wacore_noise::handshake"));
        assert!(is_protocol_target("whatsapp_rust_sqlite_storage::store"));
        assert!(!is_protocol_target("zapfast::backend::worker"));
    }

    #[test]
    fn a_failed_version_fetch_names_its_cause() {
        let cases = [
            (
                format!("HTTP request to {SW} returned status 403: HTTP status 403"),
                "could not fetch the WhatsApp Web version (HTTP status 403)",
            ),
            (
                format!("could not find 'client_revision' in the response from {SW}"),
                "could not fetch the WhatsApp Web version (unparsable response)",
            ),
            (
                format!("could not decode the response body from {SW}: invalid utf-8"),
                "could not fetch the WhatsApp Web version (unparsable response)",
            ),
            (
                format!(
                    "HTTP request to {SW} failed: rustls: invalid peer certificate: UnknownIssuer"
                ),
                "could not fetch the WhatsApp Web version (TLS failure)",
            ),
            (
                format!("HTTP request to {SW} failed: timeout: global"),
                "could not fetch the WhatsApp Web version (timed out)",
            ),
            (
                format!("HTTP request to {SW} failed: host not found"),
                "could not fetch the WhatsApp Web version (host not found)",
            ),
            (
                format!("HTTP request to {SW} failed: io: Connection refused (os error 111)"),
                "could not fetch the WhatsApp Web version (connection failed)",
            ),
            (
                format!("HTTP request to {SW} failed: something new"),
                "could not fetch the WhatsApp Web version (request failed)",
            ),
        ];
        for (cause, expected) in cases {
            assert_eq!(protocol_summary(&version_failure(&cause)), expected);
        }
        assert_eq!(
            protocol_summary("Failed to connect: version fetch timed out after 20s. Will retry..."),
            "timed out fetching the WhatsApp Web version"
        );
    }

    #[test]
    fn a_status_is_exactly_three_digits() {
        for cause in [
            "returned status 4031234567@s.whatsapp.net",
            "returned status 12@lid",
            "returned status 999",
        ] {
            assert_eq!(
                protocol_summary(&version_failure(cause)),
                "could not fetch the WhatsApp Web version (request failed)"
            );
        }
    }

    #[test]
    fn a_failed_transport_names_its_stage() {
        let cases = [
            (
                "TLS to 157.240.0.1:443 failed: invalid peer certificate: UnknownIssuer",
                "TLS connection to WhatsApp failed (certificate rejected)",
            ),
            (
                "TLS through the proxy failed: connection reset by peer",
                "TLS connection to WhatsApp failed",
            ),
            (
                "WebSocket connect to 157.240.0.1:443 failed: \
                 expected HTTP 101 Switching Protocols, got status code 403",
                "WebSocket connect to WhatsApp failed (HTTP status 403)",
            ),
            (
                "WebSocket connect to [2a03:2880::1]:443 failed: connection reset by peer",
                "WebSocket connect to WhatsApp failed",
            ),
            (
                "Could not resolve web.whatsapp.com: failed to lookup address information",
                "could not resolve WhatsApp's address",
            ),
            (
                "Could not reach web.whatsapp.com: Connection refused (os error 111)",
                "could not reach WhatsApp's servers",
            ),
        ];
        for (cause, expected) in cases {
            assert_eq!(protocol_summary(&transport_failure(cause)), expected);
        }
        assert_eq!(
            protocol_summary(
                "Failed to connect: transport connect timed out after 20s. Will retry..."
            ),
            "timed out connecting to WhatsApp"
        );
        assert_eq!(
            protocol_summary(
                "Transient connect failure, will retry: Timed out waiting for handshake response"
            ),
            "timed out waiting for the WhatsApp handshake"
        );
    }

    #[test]
    fn a_snapshot_mismatch_keeps_its_counts_and_nothing_else() {
        assert_eq!(
            protocol_summary("Snapshot regular_high v812 MAC mismatch over 345 records"),
            "app-state snapshot of regular_high: MAC mismatch, 345 records"
        );
        assert_eq!(
            protocol_summary(
                "Snapshot regular_high v812 MAC mismatch: computed=ab12, expected=cd34, \
                 ltHash=ef56, the fold folded 340 of 345 records (5 carrying no index), \
                 key probe says the snapshot's key decodes its own record"
            ),
            "app-state snapshot of regular_high: MAC mismatch, 345 records, 340 folded, 5 without an index, the key decodes its own record"
        );
        assert_eq!(
            protocol_summary("Snapshot 123@s.whatsapp.net v1 MAC mismatch over 2 records"),
            "protocol diagnostic (private details omitted)"
        );
    }

    #[test]
    fn snapshot_recovery_logs_name_collection_and_stage_without_private_values() {
        let cases = [
            (
                "Snapshot regular_low v253 MAC mismatch over 31 records",
                "app-state snapshot of regular_low: MAC mismatch, 31 records",
            ),
            (
                "Asking the primary device to send back RegularLow: its snapshot did not validate here",
                "app-state regular_low recovery request attempted",
            ),
            (
                "Could not ask the primary to rebuild RegularLow: request failed for 12345@s.whatsapp.net",
                "app-state regular_low recovery request failed",
            ),
            (
                "Recovered the regular_low collection from the primary device: 31 record(s)",
                "app-state regular_low recovery reply applied by library",
            ),
            (
                "Failed to apply the snapshot recovery for regular_low: secret 12345@s.whatsapp.net",
                "app-state regular_low recovery apply failed",
            ),
            (
                "Not asking the primary to rebuild RegularLow: the account has peer snapshot recovery turned off",
                "app-state regular_low peer recovery disabled",
            ),
            (
                "Snapshot regular_high v254 carries no MAC; refusing it rather than accepting unverified records",
                "app-state regular_high snapshot MAC missing",
            ),
            (
                "Snapshot regular v255 carries no key id; refusing it rather than accepting unverified records",
                "app-state regular snapshot key id missing",
            ),
            (
                "Discarding the primary's RegularLow at v255: this side already holds v257",
                "app-state regular_low recovery reply stale",
            ),
            (
                "Not asking the primary to rebuild CriticalBlock: the block list is not recovered this way",
                "app-state critical_block peer recovery unsupported",
            ),
        ];
        for (message, expected) in cases {
            assert_eq!(protocol_summary(message), expected);
        }
        assert_eq!(
            protocol_summary("Snapshot 12345@s.whatsapp.net v253 MAC mismatch over 31 records"),
            "protocol diagnostic (private details omitted)",
        );
    }

    #[test]
    fn unrelated_protocol_lines_stay_opaque() {
        for message in [
            "Failed to decrypt message from 123456789@s.whatsapp.net: timed out",
            "Received <message from=\"123456789@s.whatsapp.net\"> with a certificate",
            "HTTP request to https://mmg.whatsapp.net/v/t62 failed: timeout: global",
        ] {
            assert_eq!(
                protocol_summary(message),
                "protocol diagnostic (private details omitted)"
            );
        }
    }
}
