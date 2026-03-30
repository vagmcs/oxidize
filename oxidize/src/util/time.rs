//! Date and time utilities — pure Rust, no external dependencies.
//!
//! These helpers are compiled for both the server and the WASM client so that
//! they can be referenced from inside `#[server]` function bodies without
//! triggering the identifier-resolution issue described in `ui_api.rs`.

// The functions here are called from server-only code paths; they appear unused
// in the WASM compilation target even though they are genuinely used at runtime.
#![allow(dead_code)]

// ── Calendar helpers ──────────────────────────────────────────────────────────

fn is_leap(y: u64) -> bool {
    (y % 4 == 0 && y % 100 != 0) || y % 400 == 0
}

/// Gregorian days elapsed since 1970-01-01 for the given calendar date.
fn days_since_epoch(year: u64, month: u64, day: u64) -> u64 {
    let mut days = 0u64;
    for y in 1970..year {
        days += if is_leap(y) { 366 } else { 365 };
    }
    let month_days: [u64; 12] = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    for &md in &month_days[..(month as usize - 1)] {
        days += md;
    }
    days + day - 1
}

/// Decompose epoch seconds into `(year, month, day)`.
fn ymd_from_epoch(secs: u64) -> (u64, u64, u64) {
    let mut remaining = secs / 86400;
    let mut year = 1970u64;
    loop {
        let diy = if is_leap(year) { 366 } else { 365 };
        if remaining < diy {
            break;
        }
        remaining -= diy;
        year += 1;
    }
    let month_days: [u64; 12] = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut month = 1u64;
    for &md in &month_days {
        if remaining < md {
            break;
        }
        remaining -= md;
        month += 1;
    }
    (year, month, remaining + 1)
}

/// Decompose epoch seconds into `(year, month, day, hour, minute, second)`.
fn epoch_secs_to_parts(secs: u64) -> (u64, u64, u64, u64, u64, u64) {
    let s = secs % 60;
    let mins = secs / 60;
    let mi = mins % 60;
    let hours = mins / 60;
    let h = hours % 24;
    let (y, mo, d) = ymd_from_epoch(secs);
    (y, mo, d, h, mi, s)
}

// ── Parsing ───────────────────────────────────────────────────────────────────

/// Parse an RFC 3339 string to Unix epoch seconds (UTC).
///
/// Handles the `Z` suffix and `±HH:MM` offsets; sub-second precision is
/// truncated.
fn parse_rfc3339(s: &str) -> Option<u64> {
    let t = s.find('T')?;
    let date = &s[..t];
    let rest = &s[t + 1..];

    let dp: Vec<&str> = date.splitn(3, '-').collect();
    if dp.len() < 3 {
        return None;
    }
    let year: u64 = dp[0].parse().ok()?;
    let month: u64 = dp[1].parse().ok()?;
    let day: u64 = dp[2].parse().ok()?;

    let (time_str, offset_secs): (&str, i64) = if rest.ends_with('Z') {
        (&rest[..rest.len() - 1], 0)
    } else if let Some(pos) = rest.rfind('+').filter(|&i| i > 0) {
        let tz: Vec<&str> = rest[pos + 1..].splitn(2, ':').collect();
        let oh: i64 = tz.first().and_then(|s| s.parse().ok()).unwrap_or(0);
        let om: i64 = tz.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        (&rest[..pos], -(oh * 3600 + om * 60))
    } else if let Some(pos) = rest.rfind('-').filter(|&i| i > 0) {
        let tz: Vec<&str> = rest[pos + 1..].splitn(2, ':').collect();
        let oh: i64 = tz.first().and_then(|s| s.parse().ok()).unwrap_or(0);
        let om: i64 = tz.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
        (&rest[..pos], oh * 3600 + om * 60)
    } else {
        (rest, 0)
    };

    let tp: Vec<&str> = time_str.splitn(3, ':').collect();
    if tp.len() < 3 {
        return None;
    }
    let hour: i64 = tp[0].parse().ok()?;
    let min: i64 = tp[1].parse().ok()?;
    let sec: i64 = tp[2].split('.').next()?.parse().ok()?;

    let epoch = days_since_epoch(year, month, day) as i64 * 86400
        + hour * 3600
        + min * 60
        + sec
        + offset_secs;
    if epoch < 0 {
        return None;
    }
    Some(epoch as u64)
}

// ── Formatting ────────────────────────────────────────────────────────────────

/// Compute an RFC 3339 UTC timestamp for `days_ago` days before now.
pub fn cutoff_rfc3339(days_ago: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let cutoff = now.saturating_sub(days_ago * 86400);
    let (y, mo, d, h, mi, s) = epoch_secs_to_parts(cutoff);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Format an RFC 3339 UTC timestamp for the current moment.
///
/// Output format: `YYYY-MM-DDTHH:MM:SSZ`
pub fn now_rfc3339() -> String {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let (y, mo, d, h, mi, s) = epoch_secs_to_parts(secs);
    format!("{y:04}-{mo:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

/// Format a human-readable relative age from an optional RFC 3339 timestamp.
///
/// Examples: `"just now"`, `"5m ago"`, `"3h ago"`, `"2d ago"`, `"Jan 12"`,
/// `"Jan 12, 2023"`.
pub fn format_age(published_at: Option<&str>) -> String {
    let ts = match published_at {
        Some(s) => s,
        None => return "unknown".to_string(),
    };
    let pub_secs = match parse_rfc3339(ts) {
        Some(s) => s,
        None => return "unknown".to_string(),
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let diff = now.saturating_sub(pub_secs);

    if diff < 60 {
        "just now".to_string()
    } else if diff < 3_600 {
        format!("{}m ago", diff / 60)
    } else if diff < 86_400 * 2 {
        format!("{}h ago", diff / 3_600)
    } else if diff < 86_400 * 30 {
        format!("{}d ago", diff / 86_400)
    } else {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let (pub_year, pub_month, pub_day) = ymd_from_epoch(pub_secs);
        let (now_year, _, _) = ymd_from_epoch(now);
        let mon = MONTHS[(pub_month.saturating_sub(1)) as usize % 12];
        if pub_year == now_year {
            format!("{mon} {pub_day}")
        } else {
            format!("{mon} {pub_day}, {pub_year}")
        }
    }
}
