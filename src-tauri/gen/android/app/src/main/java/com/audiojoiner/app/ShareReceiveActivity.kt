package com.audiojoiner.app

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity
import org.json.JSONArray
import org.json.JSONObject
import java.io.File

/**
 * Share-sheet entry: validates MIME, copies into app storage, and opens [MainActivity].
 * The copied paths are queued in `pending-share.json` under [android.content.Context.getDataDir],
 * which is Tauri's `app_data_dir` on Android. Rust imports that queue into the inbox.
 */
class ShareReceiveActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val current = intent
        if (current == null) {
            finishWithError()
            return
        }
        when (current.action) {
            Intent.ACTION_SEND, Intent.ACTION_SEND_MULTIPLE -> importUris(urisFrom(current))
            else -> finishWithError()
        }
    }

    private fun urisFrom(intent: Intent): List<Uri> {
        val many = intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)
        if (!many.isNullOrEmpty()) return many
        val one = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
        if (one != null) return listOf(one)
        val clip = intent.clipData
        if (clip != null && clip.itemCount > 0) {
            return List(clip.itemCount) { clip.getItemAt(it).uri }
        }
        val data = intent.data
        return if (data != null) listOf(data) else emptyList()
    }

    private fun importUris(uris: List<Uri>) {
        if (uris.isEmpty()) {
            finishWithError()
            return
        }
        val mime = intent?.type ?: "application/octet-stream"
        val inboxDir = ShareFileCopier.inboxDirectory(this)
        val queued = JSONArray()

        for (uri in uris) {
            val name = ShareFileCopier.queryDisplayName(contentResolver, uri)
            val header = ShareFileCopier.readHeader(contentResolver, uri, 16)
            val verdict = ShareMimeValidator.validate(mime, name, header)
            if (!verdict.accepted) {
                toast(getString(R.string.share_reject_generic))
                finish()
                return
            }
            val dest = try {
                ShareFileCopier.copyToInbox(contentResolver, uri, inboxDir, name, verdict.kind)
            } catch (_: Exception) {
                toast(getString(R.string.share_copy_failed))
                finish()
                return
            }
            val durationMs = try {
                AudioDurationProbe.durationMs(dest.absolutePath)
            } catch (_: Exception) {
                toast(getString(R.string.share_decode_failed))
                finish()
                return
            }
            queued.put(
                JSONObject()
                    .put("path", dest.absolutePath)
                    .put("durationMs", durationMs),
            )
        }

        try {
            enqueue(queued)
        } catch (_: Exception) {
            toast(getString(R.string.share_copy_failed))
            finish()
            return
        }

        startActivity(
            Intent(this, MainActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
            },
        )
        finish()
    }

    private fun enqueue(fresh: JSONArray) {
        val dir = dataDir
        val file = File(dir, "pending-share.json")
        val merged = JSONArray()
        if (file.isFile) {
            try {
                val existing = JSONArray(file.readText())
                for (i in 0 until existing.length()) {
                    merged.put(existing.get(i))
                }
            } catch (_: Exception) {
                // A broken queue is replaced by the files just copied.
            }
        }
        for (i in 0 until fresh.length()) {
            merged.put(fresh.get(i))
        }
        val tmp = File(dir, "pending-share.json.tmp")
        tmp.writeText(merged.toString())
        if (!tmp.renameTo(file)) {
            file.writeText(merged.toString())
            tmp.delete()
        }
    }

    private fun toast(message: String) {
        Toast.makeText(applicationContext, message, Toast.LENGTH_LONG).show()
    }

    private fun finishWithError() {
        toast(getString(R.string.share_reject_generic))
        finish()
    }
}
