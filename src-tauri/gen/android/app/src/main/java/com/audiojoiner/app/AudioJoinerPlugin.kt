package com.audiojoiner.app

import android.app.Activity
import app.tauri.annotation.Command
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.Plugin
import org.json.JSONArray
import org.json.JSONObject

@TauriPlugin
class AudioJoinerPlugin(private val activity: Activity) : Plugin(activity) {

    @Command
    fun takePendingShareImports(invoke: Invoke) {
        val batch = PendingShareStore.takePendingForActiveBatch()
        val imports = if (batch.isNotEmpty()) batch else PendingShareStore.takeAllPending()
        val arr = JSONArray()
        for (item in imports) {
            arr.put(
                JSONObject()
                    .put("path", item.path)
                    .put("originalName", item.originalName)
                    .put("kind", item.kind.name),
            )
        }
        invoke.resolve(arr.toString())
    }

    @Command
    fun decodeProbeDuration(invoke: Invoke) {
        val path = invoke.getString("path") ?: run {
            invoke.reject("path required")
            return
        }
        try {
            val ms = AudioDurationProbe.durationMs(path)
            invoke.resolve(ms.toString())
        } catch (e: Exception) {
            invoke.reject(activity.getString(R.string.share_decode_failed))
        }
    }
}