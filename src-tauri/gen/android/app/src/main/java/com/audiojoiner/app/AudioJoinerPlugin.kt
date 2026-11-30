package com.audiojoiner.app

import android.app.Activity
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
}