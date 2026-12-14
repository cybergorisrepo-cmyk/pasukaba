// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.splashscreen.SplashScreen.Companion.installSplashScreen
import com.koolhippo.pasukaba.ui.PasukabaApp
import java.io.File

class MainActivity : ComponentActivity() {
    private var incoming by mutableStateOf<Uri?>(null)

    override fun onCreate(savedInstanceState: Bundle?) {
        installSplashScreen()
        super.onCreate(savedInstanceState)
        installCrashLog(filesDir)
        enableEdgeToEdge()
        if (savedInstanceState == null) incoming = intent.sharedImage()
        setContent { PasukabaApp(incoming) { incoming = null } }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        intent.sharedImage()?.let { incoming = it }
    }
}

/** "Share to Pasukaba" from the gallery. */
private fun Intent.sharedImage(): Uri? {
    if (action != Intent.ACTION_SEND || type?.startsWith("image/") != true) return null
    @Suppress("DEPRECATION")
    return if (Build.VERSION.SDK_INT >= 33) getParcelableExtra(Intent.EXTRA_STREAM, Uri::class.java)
    else getParcelableExtra(Intent.EXTRA_STREAM) as? Uri
}

/**
 * Keeps a short local crash note (app-private storage, never uploaded) so the app can
 * apologise next time and the person can mention it in feedback. The system still closes the app.
 */
private fun installCrashLog(dir: File) {
    val previous = Thread.getDefaultUncaughtExceptionHandler()
    Thread.setDefaultUncaughtExceptionHandler { t, e ->
        runCatching {
            File(dir, "last-crash.txt").writeText("Pasukaba ${BuildConfig.VERSION_NAME}\n${Log.getStackTraceString(e)}")
        }
        previous?.uncaughtException(t, e)
    }
}
