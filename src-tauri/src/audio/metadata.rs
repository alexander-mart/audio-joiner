use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};

use super::error::{AudioError, AudioResult, ImportMetadata};

#[cfg(target_os = "linux")]
use super::linux_util::{run_ffprobe_json, which_on_path};

/// Seconds of silence inserted between notes when joining (SPEC: ~0.4 s).
pub const SILENCE_BETWEEN_NOTES_SEC: f64 = 0.4;

/// Target sample rate for the Linux speech encode pipeline (mono PCM).
pub const SPEECH_SAMPLE_RATE: u32 = 22_050;

/// Returns duration in whole milliseconds via ffprobe.
pub fn probe_duration_ms(path: &Path) -> AudioResult<i64> {
    #[cfg(target_os = "linux")]
    {
        let json = run_ffprobe_json(path, &[
            "-show_entries",
            "format=duration",
            "-of",
            "json",
        ])?;
        let duration = json
            .pointer("/format/duration")
            .and_then(|v| v.as_str())
            .ok_or_else(|| AudioError::InvalidDuration("missing format.duration".into()))?;
        let secs: f64 = duration
            .parse()
            .map_err(|_| AudioError::InvalidDuration(duration.to_string()))?;
        if !secs.is_finite() || secs < 0.0 {
            return Err(AudioError::InvalidDuration(duration.to_string()));
        }
        return Ok((secs * 1000.0).round() as i64);
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Err(AudioError::UnsupportedPlatform)
    }
}

/// SHA-256 hex digest of file contents.
pub fn content_hash_sha256(path: &Path) -> AudioResult<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Title and `recorded_at` ISO string for a newly imported file.
pub fn probe_import_metadata(path: &Path) -> AudioResult<ImportMetadata> {
    let filename = path
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| path.display().to_string());

    let stem = Path::new(&filename)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or(filename.clone());

    if let Some(parsed) = parse_miui_filename(&stem) {
        return Ok(ImportMetadata {
            title: parsed.title,
            recorded_at: parsed.recorded_at,
            source_path: path.to_path_buf(),
        });
    }

    if let Some(id3) = probe_id3_tags(path)? {
        let title = id3
            .title
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| humanize_stem(&stem));
        let recorded_at = id3
            .recorded_at
            .or_else(|| mtime_iso(path).ok())
            .unwrap_or_else(|| Local::now().format("%+").to_string());
        return Ok(ImportMetadata {
            title,
            recorded_at,
            source_path: path.to_path_buf(),
        });
    }

    let recorded_at = mtime_iso(path)?;
    Ok(ImportMetadata {
        title: humanize_stem(&stem),
        recorded_at,
        source_path: path.to_path_buf(),
    })
}

struct ParsedMiui {
    title: String,
    recorded_at: String,
}

struct Id3Hints {
    title: Option<String>,
    recorded_at: Option<String>,
}

pub(super) fn parse_miui_filename_for_test(stem: &str) -> Option<ParsedMiui> {
    parse_miui_filename(stem)
}

fn parse_miui_filename(stem: &str) -> Option<ParsedMiui> {
    if let Some(date) = parse_leading_digits(stem, 8) {
        if stem.len() == date.len() {
            return Some(ParsedMiui {
                title: "Recording".into(),
                recorded_at: miui_date_only_iso(stem)?,
            });
        }
        let rest = &stem[date.len()..];
        // yyyyMMdd_HHmmss_optional
        if let Some(after) = rest.strip_prefix('_') {
            if after.len() >= 6 && after[..6].chars().all(|c| c.is_ascii_digit()) {
                let time = &after[..6];
                let title = after[6..].strip_prefix('_').map(str::trim).filter(|s| !s.is_empty());
                let recorded_at = miui_datetime_iso(stem, Some(time))?;
                return Some(ParsedMiui {
                    title: title
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "Recording".to_string()),
                    recorded_at,
                });
            }
            // yyyyMMdd_HHmm (4-digit time)
            if after.len() >= 4 && after[..4].chars().all(|c| c.is_ascii_digit()) {
                let hhmm = &after[..4];
                let title = after[4..].strip_prefix('_').map(str::trim).filter(|s| !s.is_empty());
                let recorded_at = miui_datetime_iso_hhmm(stem, hhmm)?;
                return Some(ParsedMiui {
                    title: title
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "Recording".to_string()),
                    recorded_at,
                });
            }
            // yyyyMMdd_title (date only)
            let title = after.trim();
            if !title.is_empty() {
                let recorded_at = miui_date_only_iso(stem)?;
                return Some(ParsedMiui {
                    title: title.to_string(),
                    recorded_at,
                });
            }
        }
        // yyyyMMdd-HHmmss
        if let Some(after) = rest.strip_prefix('-') {
            if after.len() >= 6 && after[..6].chars().all(|c| c.is_ascii_digit()) {
                let time = &after[..6];
                let title = after[6..].strip_prefix('_').map(str::trim).filter(|s| !s.is_empty());
                let recorded_at = miui_datetime_iso(stem, Some(time))?;
                return Some(ParsedMiui {
                    title: title
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| "Recording".to_string()),
                    recorded_at,
                });
            }
        }
    }

    // yyyy-MM-dd_HH-mm-ss
    if stem.len() >= 19
        && stem.as_bytes().get(4) == Some(&b'-')
        && stem.as_bytes().get(7) == Some(&b'-')
        && stem.as_bytes().get(10) == Some(&b'_')
        && stem.as_bytes().get(13) == Some(&b'-')
        && stem.as_bytes().get(16) == Some(&b'-')
    {
        let date = &stem[0..10];
        let time = &stem[11..19];
        if NaiveDate::parse_from_str(date, "%Y-%m-%d").is_ok() {
            let title = stem.get(20..).map(str::trim).filter(|s| !s.is_empty());
            let naive = NaiveDateTime::parse_from_str(
                &format!("{date} {}", time.replace('-', ":")),
                "%Y-%m-%d %H:%M:%S",
            )
            .ok()?;
            return Some(ParsedMiui {
                title: title
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| "Recording".to_string()),
                recorded_at: local_from_naive(naive),
            });
        }
    }

    None
}

fn parse_leading_digits(stem: &str, n: usize) -> Option<&str> {
    if stem.len() < n || !stem[..n].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(&stem[..n])
}

fn miui_date_only_iso(stem: &str) -> Option<String> {
    let date = parse_leading_digits(stem, 8)?;
    Some(format!(
        "{}-{}-{}",
        &date[0..4],
        &date[4..6],
        &date[6..8]
    ))
}

fn miui_datetime_iso(stem: &str, time: Option<&str>) -> Option<String> {
    let date = parse_leading_digits(stem, 8)?;
    let time = time?;
    if time.len() != 6 {
        return None;
    }
    let naive = NaiveDateTime::parse_from_str(
        &format!(
            "{}-{}-{} {}:{}:{}",
            &date[0..4],
            &date[4..6],
            &date[6..8],
            &time[0..2],
            &time[2..4],
            &time[4..6]
        ),
        "%Y-%m-%d %H:%M:%S",
    )
    .ok()?;
    Some(local_from_naive(naive))
}

fn miui_datetime_iso_hhmm(stem: &str, hhmm: &str) -> Option<String> {
    let date = parse_leading_digits(stem, 8)?;
    let naive = NaiveDateTime::parse_from_str(
        &format!(
            "{}-{}-{} {}:{}:00",
            &date[0..4],
            &date[4..6],
            &date[6..8],
            &hhmm[0..2],
            &hhmm[2..4]
        ),
        "%Y-%m-%d %H:%M:%S",
    )
    .ok()?;
    Some(local_from_naive(naive))
}

fn local_from_naive(naive: NaiveDateTime) -> String {
    let local: DateTime<Local> = Local
        .from_local_datetime(&naive)
        .single()
        .unwrap_or_else(|| Local.from_utc_datetime(&naive));
    local.format("%+").to_string()
}

fn probe_id3_tags(path: &Path) -> AudioResult<Option<Id3Hints>> {
    #[cfg(target_os = "linux")]
    {
        if which_on_path("ffprobe").is_none() {
            return Ok(None);
        }
        let json = run_ffprobe_json(
            path,
            &[
                "-show_entries",
                "format_tags=title:date:creation_time:TYER:TDRC:TIT2",
                "-of",
                "json",
            ],
        )?;
        let tags = json.pointer("/format/tags");
        let Some(tags) = tags.and_then(|t| t.as_object()) else {
            return Ok(None);
        };
        let title = tags
            .get("title")
            .or_else(|| tags.get("TIT2"))
            .and_then(|v| v.as_str())
            .map(|s| s.to_string());
        let date_raw = tags
            .get("date")
            .or_else(|| tags.get("TDRC"))
            .or_else(|| tags.get("TYER"))
            .or_else(|| tags.get("creation_time"))
            .and_then(|v| v.as_str());
        let recorded_at = date_raw.and_then(parse_id3_date);
        if title.is_none() && recorded_at.is_none() {
            return Ok(None);
        }
        Ok(Some(Id3Hints { title, recorded_at }))
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Ok(None)
    }
}

fn parse_id3_date(raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.len() == 4 && raw.chars().all(|c| c.is_ascii_digit()) {
        return Some(raw.to_string());
    }
    if raw.len() >= 10 {
        if let Ok(nd) = NaiveDate::parse_from_str(&raw[..10], "%Y-%m-%d") {
            if raw.len() == 10 {
                return Some(nd.format("%Y-%m-%d").to_string());
            }
        }
    }
    if let Ok(dt) = DateTime::parse_from_rfc3339(raw) {
        return Some(dt.with_timezone(&Local).format("%+").to_string());
    }
    if let Ok(ndt) = NaiveDateTime::parse_from_str(raw, "%Y-%m-%d %H:%M:%S") {
        return Some(local_from_naive(ndt));
    }
    None
}

fn mtime_iso(path: &Path) -> AudioResult<String> {
    let meta = std::fs::metadata(path)?;
    let modified = meta.modified()?;
    let duration = modified
        .duration_since(UNIX_EPOCH)
        .map_err(|e| AudioError::Metadata(format!("mtime before epoch: {e}")))?;
    let utc = Utc
        .timestamp_opt(duration.as_secs() as i64, duration.subsec_nanos())
        .single()
        .ok_or_else(|| AudioError::Metadata("invalid mtime".into()))?;
    Ok(utc.with_timezone(&Local).format("%+").to_string())
}

fn humanize_stem(stem: &str) -> String {
    if stem.is_empty() {
        return "Recording".to_string();
    }
    stem.replace('_', " ")
}

#[cfg(test)]
mod tests {
    use super::parse_miui_filename_for_test;

    #[test]
    fn miui_compact_datetime() {
        let parsed = parse_miui_filename_for_test("20261129_213400_shop").expect("parsed");
        assert_eq!(parsed.title, "shop");
        assert!(parsed.recorded_at.contains("2026-11-29"));
        assert!(parsed.recorded_at.contains('T'));
    }

    #[test]
    fn miui_date_only() {
        let parsed = parse_miui_filename_for_test("20261129").expect("parsed");
        assert_eq!(parsed.recorded_at, "2026-11-29");
    }
}