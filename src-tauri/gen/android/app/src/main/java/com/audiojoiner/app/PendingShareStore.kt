package com.audiojoiner.app

import java.util.UUID
import java.util.concurrent.ConcurrentHashMap

data class PendingImport(
    val path: String,
    val originalName: String,
    val kind: ShareMimeValidator.FileKind,
)

/**
 * Inbox imports waiting for topic assignment. Several files from one share share one batch id.
 */
object PendingShareStore {
    private val batches = ConcurrentHashMap<String, List<PendingImport>>()
    private var activeBatch: String? = null

    fun createBatch(): String = UUID.randomUUID().toString()

    fun putBatch(batchId: String, imports: List<PendingImport>) {
        batches[batchId] = imports
    }

    fun markActiveBatch(batchId: String) {
        activeBatch = batchId
    }

    fun takePendingForActiveBatch(): List<PendingImport> {
        val id = activeBatch ?: return emptyList()
        activeBatch = null
        return batches.remove(id) ?: emptyList()
    }

    fun takeAllPending(): List<PendingImport> = batches.values.flatten().also { batches.clear() }
}