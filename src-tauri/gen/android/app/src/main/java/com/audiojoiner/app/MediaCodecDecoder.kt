package com.audiojoiner.app

import android.media.MediaCodec
import android.media.MediaExtractor
import android.media.MediaFormat
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder

/**
 * Decode local copies with [MediaExtractor] + [MediaCodec] (system decoders only).
 */
object MediaCodecDecoder {
    const val TARGET_SAMPLE_RATE = 22_050

    class DecodeException(message: String) : Exception(message)

    fun decodeToPcmS16Le(
        source: File,
        startMs: Long,
        durationMs: Long?,
        targetSampleRate: Int = TARGET_SAMPLE_RATE,
    ): ByteArray {
        val extractor = MediaExtractor()
        try {
            extractor.setDataSource(source.absolutePath)
            val track = selectAudioTrack(extractor)
                ?: throw DecodeException("no audio track in file")
            extractor.selectTrack(track)
            val format = extractor.getTrackFormat(track)
            val mime = format.getString(MediaFormat.KEY_MIME)
                ?: throw DecodeException("missing MIME on audio track")

            if (startMs > 0) {
                extractor.seekTo(startMs * 1000, MediaExtractor.SEEK_TO_CLOSEST_SYNC)
            }

            val codec = MediaCodec.createDecoderByType(mime)
            try {
                codec.configure(format, null, null, 0)
                codec.start()

                val maxDurationUs = durationMs?.times(1000)
                val pcmChunks = ArrayList<ByteArray>()
                var decodedUs = 0L
                var inputDone = false
                val bufferInfo = MediaCodec.BufferInfo()

                while (true) {
                    if (!inputDone) {
                        val inIndex = codec.dequeueInputBuffer(10_000)
                        if (inIndex >= 0) {
                            val inBuf = codec.getInputBuffer(inIndex)!!
                            val sampleSize = extractor.readSampleData(inBuf, 0)
                            if (sampleSize < 0) {
                                codec.queueInputBuffer(
                                    inIndex,
                                    0,
                                    0,
                                    0,
                                    MediaCodec.BUFFER_FLAG_END_OF_STREAM,
                                )
                                inputDone = true
                            } else {
                                val pts = extractor.sampleTime
                                if (maxDurationUs != null && decodedUs + (pts - decodedUs) > maxDurationUs) {
                                    codec.queueInputBuffer(
                                        inIndex,
                                        0,
                                        0,
                                        pts,
                                        MediaCodec.BUFFER_FLAG_END_OF_STREAM,
                                    )
                                    inputDone = true
                                } else {
                                    codec.queueInputBuffer(inIndex, 0, sampleSize, pts, 0)
                                    extractor.advance()
                                }
                            }
                        }
                    }

                    val outIndex = codec.dequeueOutputBuffer(bufferInfo, 10_000)
                    when {
                        outIndex >= 0 -> {
                            val outBuf = codec.getOutputBuffer(outIndex)!!
                            val chunk = ByteArray(bufferInfo.size)
                            outBuf.get(chunk)
                            pcmChunks.add(chunk)
                            codec.releaseOutputBuffer(outIndex, false)
                            if (bufferInfo.flags and MediaCodec.BUFFER_FLAG_END_OF_STREAM != 0) {
                                break
                            }
                        }
                        outIndex == MediaCodec.INFO_OUTPUT_FORMAT_CHANGED -> {
                            val outFormat = codec.outputFormat
                            val rate = outFormat.getInteger(MediaFormat.KEY_SAMPLE_RATE)
                            val channels = outFormat.getInteger(MediaFormat.KEY_CHANNEL_COUNT)
                            if (channels > 1) {
                                // Downmix handled in normalize step.
                            }
                            if (rate != targetSampleRate) {
                                // Resampled below.
                            }
                        }
                    }
                }

                val joined = pcmChunks.fold(ByteArray(0)) { acc, bytes -> acc + bytes }
                val channels = format.getInteger(MediaFormat.KEY_CHANNEL_COUNT, 1)
                val sampleRate = format.getInteger(MediaFormat.KEY_SAMPLE_RATE, targetSampleRate)
                return PcmResampler.toMonoS16Le(joined, channels, sampleRate, targetSampleRate)
            } finally {
                codec.stop()
                codec.release()
            }
        } catch (e: IllegalStateException) {
            throw DecodeException(e.message ?: "decoder failed")
        } finally {
            extractor.release()
        }
    }

    @JvmStatic
    fun nativeDecodeBridge(
        path: String,
        startMs: Long,
        durationMs: Long,
        targetRate: Int,
    ): ByteArray = decodeToPcmS16Le(File(path), startMs, durationMs.takeIf { it >= 0 }, targetRate)

    private fun selectAudioTrack(extractor: MediaExtractor): Int? {
        for (i in 0 until extractor.trackCount) {
            val f = extractor.getTrackFormat(i)
            val mime = f.getString(MediaFormat.KEY_MIME) ?: continue
            if (mime.startsWith("audio/")) return i
        }
        return null
    }
}

private object PcmResampler {
    fun toMonoS16Le(
        interleaved: ByteArray,
        channels: Int,
        sourceRate: Int,
        targetRate: Int,
    ): ByteArray {
        val shorts = bytesToShorts(interleaved)
        val mono = if (channels <= 1) shorts else downmix(shorts, channels)
        return if (sourceRate == targetRate) {
            shortsToBytes(mono)
        } else {
            shortsToBytes(linearResample(mono, sourceRate, targetRate))
        }
    }

    private fun bytesToShorts(bytes: ByteArray): ShortArray {
        val buf = ByteBuffer.wrap(bytes).order(ByteOrder.LITTLE_ENDIAN)
        val count = bytes.size / 2
        val out = ShortArray(count)
        for (i in 0 until count) out[i] = buf.short
        return out
    }

    private fun shortsToBytes(samples: ShortArray): ByteArray {
        val buf = ByteBuffer.allocate(samples.size * 2).order(ByteOrder.LITTLE_ENDIAN)
        for (s in samples) buf.putShort(s)
        return buf.array()
    }

    private fun downmix(interleaved: ShortArray, channels: Int): ShortArray {
        val frames = interleaved.size / channels
        val out = ShortArray(frames)
        for (f in 0 until frames) {
            var sum = 0
            for (c in 0 until channels) {
                sum += interleaved[f * channels + c]
            }
            out[f] = (sum / channels).toShort()
        }
        return out
    }

    private fun linearResample(input: ShortArray, sourceRate: Int, targetRate: Int): ShortArray {
        if (input.isEmpty()) return input
        val ratio = targetRate.toDouble() / sourceRate.toDouble()
        val outLen = (input.size * ratio).toInt().coerceAtLeast(1)
        val out = ShortArray(outLen)
        for (i in 0 until outLen) {
            val srcPos = i / ratio
            val i0 = srcPos.toInt().coerceIn(0, input.lastIndex)
            val i1 = (i0 + 1).coerceAtMost(input.lastIndex)
            val frac = srcPos - i0
            val sample = input[i0] * (1 - frac) + input[i1] * frac
            out[i] = sample.toInt().coerceIn(Short.MIN_VALUE.toInt(), Short.MAX_VALUE.toInt()).toShort()
        }
        return out
    }
}