package com.audiojoiner.app

import android.content.ContentResolver
import android.net.Uri
import android.provider.OpenableColumns
import java.io.File
import java.io.FileOutputStream
import java.io.InputStream
import java.util.UUID

object ShareFileCopier {
    fun inboxDirectory(context: android.content.Context): File {
        val dir = File(context.filesDir, "inbox")
        if (!dir.exists()) dir.mkdirs()
        return dir
    }

    fun queryDisplayName(resolver: ContentResolver, uri: Uri): String? {
        resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { c ->
            if (c.moveToFirst()) {
                val idx = c.getColumnIndex(OpenableColumns.DISPLAY_NAME)
                if (idx >= 0) return c.getString(idx)
            }
        }
        return uri.lastPathSegment
    }

    fun readHeader(resolver: ContentResolver, uri: Uri, limit: Int): ByteArray {
        resolver.openInputStream(uri)?.use { input ->
            val buf = ByteArray(limit)
            val read = input.read(buf)
            return if (read <= 0) ByteArray(0) else buf.copyOf(read)
        }
        return ByteArray(0)
    }

  fun copyToInbox(
    resolver: ContentResolver,
    uri: Uri,
    inboxDir: File,
    originalName: String?,
    kind: ShareMimeValidator.FileKind,
  ): File {
    val ext = when (kind) {
      ShareMimeValidator.FileKind.MP3 -> "mp3"
      ShareMimeValidator.FileKind.M4A_AAC -> "m4a"
    }
    val stem = (originalName ?: "import").substringBeforeLast('.')
        .replace(Regex("[^A-Za-z0-9_-]"), "_")
        .ifBlank { "import" }
    val dest = File(inboxDir, "${stem}_${UUID.randomUUID()}.${ext}")
    resolver.openInputStream(uri)?.use { input ->
      copyStream(input, dest)
    } ?: error("could not open shared stream")
    return dest
  }

    private fun copyStream(input: InputStream, dest: File) {
        FileOutputStream(dest).use { out ->
            val buf = ByteArray(64 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                out.write(buf, 0, n)
            }
        }
    }
}