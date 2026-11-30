package com.audiojoiner.app

import android.media.MediaExtractor
import android.media.MediaFormat

object AudioDurationProbe {
    fun durationMs(path: String): Long {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(path)
            for (i in 0 until extractor.trackCount) {
                val format = extractor.getTrackFormat(i)
                val mime = format.getString(MediaFormat.KEY_MIME) ?: continue
                if (!mime.startsWith("audio/")) continue
                if (format.containsKey(MediaFormat.KEY_DURATION)) {
                    return format.getLong(MediaFormat.KEY_DURATION) / 1000
                }
            }
            throw IllegalStateException("no duration")
        } finally {
            extractor.release()
        }
    }
}