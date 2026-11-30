//! Share intent MIME checks and container sniffing (MP3 / M4A–AAC only).

/// User-visible rejection (English UI).
pub const REJECT_MESSAGE: &str = "Only MP3 and M4A/AAC audio can be imported.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareFileKind {
    Mp3,
    M4aAac,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShareAcceptance {
    Accepted(ShareFileKind),
    Rejected(&'static str),
}

/// Returns a short English reason when [`validate_share`] rejects.
pub fn reject_reason(kind: &ShareAcceptance) -> Option<&'static str> {
    match kind {
        ShareAcceptance::Rejected(reason) => Some(reason),
        ShareAcceptance::Accepted(_) => None,
    }
}

/// Validates Android share MIME plus optional filename and leading bytes.
pub fn validate_share(
    mime: &str,
    file_name: Option<&str>,
    header: &[u8],
) -> ShareAcceptance {
    let mime_lower = mime.trim().to_ascii_lowercase();
    if mime_lower.starts_with("audio/") {
        if mime_lower.contains("mpeg") || mime_lower == "audio/mp3" {
            return ShareAcceptance::Accepted(ShareFileKind::Mp3);
        }
        if mime_lower.contains("mp4")
            || mime_lower.contains("m4a")
            || mime_lower.contains("aac")
            || mime_lower == "audio/x-m4a"
        {
            return ShareAcceptance::Accepted(ShareFileKind::M4aAac);
        }
        if let Some(kind) = sniff_container(file_name, header) {
            return ShareAcceptance::Accepted(kind);
        }
        return ShareAcceptance::Rejected(REJECT_MESSAGE);
    }

    if mime_lower == "application/octet-stream" {
        return match sniff_container(file_name, header) {
            Some(kind) => ShareAcceptance::Accepted(kind),
            None => ShareAcceptance::Rejected(REJECT_MESSAGE),
        };
    }

    ShareAcceptance::Rejected(REJECT_MESSAGE)
}

/// Detect MP3 or ISO-BMFF (`.m4a`) from extension and magic bytes.
pub fn sniff_container(file_name: Option<&str>, header: &[u8]) -> Option<ShareFileKind> {
    if let Some(name) = file_name {
        let lower = name.to_ascii_lowercase();
        if lower.ends_with(".mp3") {
            return Some(ShareFileKind::Mp3);
        }
        if lower.ends_with(".m4a") || lower.ends_with(".aac") {
            return Some(ShareFileKind::M4aAac);
        }
    }

    if header.len() >= 3 {
        if header[0] == 0xFF && (header[1] & 0xE0) == 0xE0 {
            return Some(ShareFileKind::Mp3);
        }
        if header.len() >= 3 && &header[0..3] == b"ID3" {
            return Some(ShareFileKind::Mp3);
        }
    }

    if header.len() >= 12 {
        if &header[4..8] == b"ftyp" {
            let brand = &header[8..12];
            if brand == b"M4A " || brand == b"mp42" || brand == b"isom" || brand == b"3gp4" {
                return Some(ShareFileKind::M4aAac);
            }
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_audio_mpeg_without_sniff() {
        assert_eq!(
            validate_share("audio/mpeg", None, &[]),
            ShareAcceptance::Accepted(ShareFileKind::Mp3)
        );
    }

    #[test]
    fn octet_stream_requires_sniff() {
        assert_eq!(
            validate_share("application/octet-stream", Some("x.mp3"), &[0xFF, 0xFB]),
            ShareAcceptance::Accepted(ShareFileKind::Mp3)
        );
        assert_eq!(
            validate_share("application/octet-stream", Some("x.txt"), b"hello"),
            ShareAcceptance::Rejected(REJECT_MESSAGE)
        );
    }
}