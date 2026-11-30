export const SILENCE_BETWEEN_SEC = 0.4;

export function formatDuration(seconds: number): string {
  if (!Number.isFinite(seconds) || seconds < 0) return "0:00";
  const total = Math.round(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const mm = h > 0 ? String(m).padStart(2, "0") : String(m);
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${mm}:${ss}` : `${m}:${ss}`;
}

/** Returns the Markdown-facing recorded-at string (YYYY-MM-DD or ISO-8601 with timezone). */
export function formatRecordedAt(iso: string): string {
  if (!iso) return "";
  if (/^\d{4}-\d{2}-\d{2}$/.test(iso)) return iso;
  if (
    /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})$/.test(iso)
  ) {
    return iso;
  }
  return iso;
}

export function segmentLabel(title: string, pieceIndex?: number, pieceTotal?: number): string {
  if (pieceIndex != null && pieceTotal != null && pieceTotal > 1) {
    return `${title} (${pieceIndex}/${pieceTotal})`;
  }
  return title;
}

export function chunkDurationSec(
  segments: { durationSec: number }[],
  silenceSec = SILENCE_BETWEEN_SEC,
): number {
  if (segments.length === 0) return 0;
  const body = segments.reduce((sum, s) => sum + s.durationSec, 0);
  const gaps = Math.max(0, segments.length - 1) * silenceSec;
  return body + gaps;
}