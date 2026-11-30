package com.audiojoiner.app

object ShareMimeValidator {
    const val REJECT_MESSAGE = "Only MP3 and M4A/AAC audio can be imported."

    enum class FileKind { MP3, M4A_AAC }

    data class Verdict(val accepted: Boolean, val kind: FileKind = FileKind.MP3, val reason: String? = null)

    fun validate(mime: String, fileName: String?, header: ByteArray): Verdict {
        val mimeLower = mime.trim().lowercase()
        if (mimeLower.startsWith("audio/")) {
            when {
                mimeLower.contains("mpeg") || mimeLower == "audio/mp3" ->
                    return Verdict(true, FileKind.MP3)
                mimeLower.contains("mp4") || mimeLower.contains("m4a") ||
                    mimeLower.contains("aac") || mimeLower == "audio/x-m4a" ->
                    return Verdict(true, FileKind.M4A_AAC)
            }
            sniff(fileName, header)?.let { return Verdict(true, it) }
            return Verdict(false, reason = REJECT_MESSAGE)
        }
        if (mimeLower == "application/octet-stream") {
            sniff(fileName, header)?.let { return Verdict(true, it) }
            return Verdict(false, reason = REJECT_MESSAGE)
        }
        return Verdict(false, reason = REJECT_MESSAGE)
    }

    private fun sniff(fileName: String?, header: ByteArray): FileKind? {
        fileName?.lowercase()?.let { name ->
            if (name.endsWith(".mp3")) return FileKind.MP3
            if (name.endsWith(".m4a") || name.endsWith(".aac")) return FileKind.M4A_AAC
        }
        if (header.size >= 2) {
            if (header[0] == 0xFF.toByte() && header[1].toInt() and 0xE0 == 0xE0) return FileKind.MP3
        }
        if (header.size >= 3 && header[0] == 'I'.code.toByte() &&
            header[1] == 'D'.code.toByte() && header[2] == '3'.code.toByte()
        ) {
            return FileKind.MP3
        }
        if (header.size >= 12 && header.copyOfRange(4, 8).contentEquals("ftyp".toByteArray())) {
            val brand = header.copyOfRange(8, 12)
            val brands = listOf("M4A ", "mp42", "isom", "3gp4")
            if (brands.any { brand.contentEquals(it.toByteArray()) }) {
                return FileKind.M4A_AAC
            }
        }
        return null
    }
}