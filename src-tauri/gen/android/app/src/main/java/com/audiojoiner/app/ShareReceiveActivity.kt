package com.audiojoiner.app

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.appcompat.app.AppCompatActivity

/**
 * Share-sheet entry: validates MIME, copies into app inbox, opens [MainActivity] for topic assign.
 */
class ShareReceiveActivity : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        when (intent?.action) {
            Intent.ACTION_SEND -> handleSingle(intent)
            Intent.ACTION_SEND_MULTIPLE -> handleMultiple(intent)
            else -> finishWithError()
        }
    }

    private fun handleSingle(intent: Intent) {
        val uri = intent.getParcelableExtra<Uri>(Intent.EXTRA_STREAM)
        if (uri == null) {
            finishWithError()
            return
        }
        importUris(listOf(uri))
    }

    private fun handleMultiple(intent: Intent) {
        val list = intent.getParcelableArrayListExtra<Uri>(Intent.EXTRA_STREAM)
        if (list.isNullOrEmpty()) {
            finishWithError()
            return
        }
        importUris(list)
    }

    private fun importUris(uris: List<Uri>) {
        val mime = intent?.type ?: "application/octet-stream"
        val inboxDir = ShareFileCopier.inboxDirectory(this)
        val batchId = PendingShareStore.createBatch()
        val copied = mutableListOf<PendingImport>()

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
            copied.add(
                PendingImport(
                    path = dest.absolutePath,
                    originalName = name ?: dest.name,
                    kind = verdict.kind,
                ),
            )
        }

        PendingShareStore.putBatch(batchId, copied)
        startActivity(
            Intent(this, MainActivity::class.java).apply {
                addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)
                putExtra(EXTRA_IMPORT_BATCH, batchId)
            },
        )
        finish()
    }

    private fun toast(message: String) {
        Toast.makeText(this, message, Toast.LENGTH_LONG).show()
    }

    private fun finishWithError() {
        toast(getString(R.string.share_reject_generic))
        finish()
    }

    companion object {
        const val EXTRA_IMPORT_BATCH = "com.audiojoiner.extra.IMPORT_BATCH"
    }
}