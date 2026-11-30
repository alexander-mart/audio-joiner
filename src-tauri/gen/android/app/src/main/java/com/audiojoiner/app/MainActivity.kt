package com.audiojoiner.app

import android.os.Bundle
import androidx.activity.enableEdgeToEdge

class MainActivity : TauriActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        val batchId = intent?.getStringExtra(ShareReceiveActivity.EXTRA_IMPORT_BATCH)
        if (batchId != null) {
            PendingShareStore.markActiveBatch(batchId)
        }
    }

    override fun onNewIntent(intent: android.content.Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        val batchId = intent.getStringExtra(ShareReceiveActivity.EXTRA_IMPORT_BATCH)
        if (batchId != null) {
            PendingShareStore.markActiveBatch(batchId)
        }
    }
}