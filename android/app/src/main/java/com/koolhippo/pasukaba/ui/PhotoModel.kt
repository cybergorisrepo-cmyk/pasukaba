// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.ui

import android.app.Application
import android.content.Context
import android.graphics.Bitmap
import android.net.Uri
import android.util.Log
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.koolhippo.pasukaba.core.Check
import com.koolhippo.pasukaba.core.Detect
import com.koolhippo.pasukaba.core.Export
import com.koolhippo.pasukaba.core.Load
import com.koolhippo.pasukaba.core.Marks
import com.koolhippo.pasukaba.core.Paper
import com.koolhippo.pasukaba.core.Pixels
import com.koolhippo.pasukaba.core.Spec
import com.koolhippo.pasukaba.core.compose
import com.koolhippo.pasukaba.core.runChecks
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Everything about the photo being worked on. Survives screen rotation; never written to disk. */
class PhotoModel(app: Application) : AndroidViewModel(app) {
    private val prefs = app.getSharedPreferences("pasukaba", Context.MODE_PRIVATE)

    var spec by mutableStateOf(Spec.byId(prefs.getString("spec", null)) ?: Spec.ALL[0])
        private set
    var paper by mutableStateOf(Paper.defaultFor(spec))
    var copies by mutableStateOf(99)

    var bitmap by mutableStateOf<Bitmap?>(null)
        private set
    private var pixels: Pixels? = null
    var taken: String? = null
        private set
    var faces by mutableStateOf(0)
        private set
    var marks by mutableStateOf<Marks?>(null)
        private set
    var auto: Marks? = null
        private set
    var result by mutableStateOf<Bitmap?>(null)
        private set
    var checks by mutableStateOf<List<Check>>(emptyList())
        private set
    var loading by mutableStateOf(false)
        private set
    /** A short message for the person (a string resource id), shown once. */
    var problem by mutableStateOf<Int?>(null)

    private var job: Job? = null

    fun chooseSpec(s: Spec) {
        if (s.id == spec.id) return
        spec = s
        paper = Paper.defaultFor(s)
        copies = 99
        prefs.edit().putString("spec", s.id).apply()
        recompute(final = true)
    }

    fun open(uri: Uri) {
        loading = true
        viewModelScope.launch {
            val r = withContext(Dispatchers.Default) {
                runCatching {
                    val p = Load.open(getApplication<Application>().contentResolver, uri)
                    val (m, n) = Detect.auto(p.bitmap)
                    Triple(p, m, n)
                }
            }
            loading = false
            r.onSuccess { (p, m, n) ->
                bitmap?.recycle()
                bitmap = p.bitmap
                pixels = Export.fromBitmap(p.bitmap)
                taken = p.taken
                faces = n
                auto = m
                marks = m
                Log.i(TAG, "photo ${p.bitmap.width}x${p.bitmap.height}, faces $n")
                recompute(final = true)
            }.onFailure { e ->
                Log.w(TAG, "open failed: $e")
                problem = if (e is Load.Problem.TooSmall) com.koolhippo.pasukaba.R.string.e_small
                else com.koolhippo.pasukaba.R.string.e_open
            }
        }
    }

    fun clear() {
        job?.cancel()
        bitmap = null
        pixels = null
        marks = null
        result = null
        checks = emptyList()
    }

    fun move(m: Marks, final: Boolean) {
        val b = bitmap ?: return
        marks = m.clamped(b.width, b.height)
        recompute(final)
    }

    fun resetMarks() {
        auto?.let { move(it, true) }
    }

    private fun recompute(final: Boolean) {
        val src = pixels ?: return
        val m = marks ?: return
        val s = spec
        job?.cancel()
        job = viewModelScope.launch {
            val dpi = if (final) 300f else 110f
            val (bmp, ch) = withContext(Dispatchers.Default) {
                val c = compose(src, s, m, dpi)
                val ch = if (final) {
                    runChecks(s, c, faces, m.tiltDeg, taken, today(), dpi)
                } else null
                Export.toBitmap(c.image) to ch
            }
            result = bmp
            if (ch != null) checks = ch
        }
    }

    suspend fun digitalJpeg(): ByteArray? {
        val src = pixels ?: return null
        val m = marks ?: return null
        val s = spec
        return withContext(Dispatchers.Default) { Export.digital(src, s, m) }
    }

    suspend fun sheetPdf(rulerText: String): ByteArray? {
        val src = pixels ?: return null
        val m = marks ?: return null
        val s = spec
        val p = paper
        val n = copies
        return withContext(Dispatchers.Default) {
            val (page, plan) = Export.sheet(src, s, m, p, n, rulerText)
            Export.pdf(page, plan).also { page.recycle() }
        }
    }

    companion object {
        const val TAG = "Pasukaba"
        fun today(): String = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
    }
}
