package com.audiojoiner.app

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.widget.Toast
import androidx.activity.result.ActivityResult
import app.tauri.annotation.ActivityCallback
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSArray
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin

@TauriPlugin
class AudioJoinerPlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun takePendingShareImports(invoke: Invoke) {
        val batch = PendingShareStore.takePendingForActiveBatch()
        val imports = if (batch.isNotEmpty()) batch else PendingShareStore.takeAllPending()
        val arr = JSArray()
        for (item in imports) {
            arr.put(
                JSObject()
                    .put("path", item.path)
                    .put("originalName", item.originalName)
                    .put("kind", item.kind.name),
            )
        }
        invoke.resolveObject(arr)
    }

    @Command
    fun decodeProbeDuration(invoke: Invoke) {
        val path = invoke.getArgs().getString("path", null)
        if (path.isNullOrEmpty()) {
            invoke.reject("path required")
            return
        }
        try {
            val ms = AudioDurationProbe.durationMs(path)
            val result = JSObject()
            result.put("durationMs", ms)
            invoke.resolve(result)
        } catch (e: Exception) {
            invoke.reject(activity.getString(R.string.share_decode_failed))
        }
    }

    @Command
    fun pickAudioFiles(invoke: Invoke) {
        val intent =
            Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "*/*"
                putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("audio/*", "application/octet-stream"))
                putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true)
            }
        startActivityForResult(invoke, intent, "pickAudioFilesResult")
    }

    @ActivityCallback
    private fun pickAudioFilesResult(invoke: Invoke, result: ActivityResult) {
        if (result.resultCode == Activity.RESULT_CANCELED) {
            invoke.resolveObject(JSArray())
            return
        }
        if (result.resultCode != Activity.RESULT_OK) {
            invoke.resolveObject(JSArray())
            return
        }
        val uris = urisFromPickerResult(result.data)
        if (uris.isEmpty()) {
            invoke.resolveObject(JSArray())
            return
        }
        Thread {
            try {
                val paths = copyPickerUrisToInbox(uris)
                val arr = JSArray()
                for (path in paths) {
                    arr.put(path)
                }
                activity.runOnUiThread { invoke.resolveObject(arr) }
            } catch (e: PickerImportException) {
                activity.runOnUiThread {
                    toast(e.userMessage)
                    invoke.reject(e.userMessage)
                }
            } catch (_: Exception) {
                val msg = activity.getString(R.string.share_copy_failed)
                activity.runOnUiThread {
                    toast(msg)
                    invoke.reject(msg)
                }
            }
        }.start()
    }

    private fun urisFromPickerResult(data: Intent?): List<Uri> {
        if (data == null) return emptyList()
        val clip = data.clipData
        if (clip != null) {
            return List(clip.itemCount) { clip.getItemAt(it).uri }
        }
        val single = data.data
        return if (single != null) listOf(single) else emptyList()
    }

    private fun copyPickerUrisToInbox(uris: List<Uri>): List<String> {
        val inboxDir = ShareFileCopier.inboxDirectory(activity)
        val paths = mutableListOf<String>()
        val resolver = activity.contentResolver

        for (uri in uris) {
            val mime = resolver.getType(uri) ?: "application/octet-stream"
            val name = ShareFileCopier.queryDisplayName(resolver, uri)
            val header = ShareFileCopier.readHeader(resolver, uri, 16)
            val verdict = ShareMimeValidator.validate(mime, name, header)
            if (!verdict.accepted) {
                throw PickerImportException(activity.getString(R.string.share_reject_generic))
            }
            val dest =
                try {
                    ShareFileCopier.copyToInbox(resolver, uri, inboxDir, name, verdict.kind)
                } catch (_: Exception) {
                    throw PickerImportException(activity.getString(R.string.share_copy_failed))
                }
            paths.add(dest.absolutePath)
        }
        return paths
    }

    private fun toast(message: String) {
        Toast.makeText(activity, message, Toast.LENGTH_LONG).show()
    }

    private class PickerImportException(val userMessage: String) : Exception(userMessage)
}