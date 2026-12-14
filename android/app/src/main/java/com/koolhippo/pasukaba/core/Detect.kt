// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import android.graphics.Bitmap
import android.graphics.PointF
import android.media.FaceDetector

/**
 * Finds faces on the phone with Android's built-in detector (no download, no
 * network). It reports the point between the eyes and the eye distance; we turn
 * that into first-guess marks that the person then fine-tunes by dragging.
 */
object Detect {
    /** Head height (chin to top of hair) is about this many eye-distances. */
    private const val HEAD_PER_EYES = 4.4f

    fun marksFromEyes(mid: Pt, eyeDist: Float): Marks {
        val head = eyeDist * HEAD_PER_EYES
        return Marks(
            Pt(mid.x, mid.y - Spec.EYE_FRACTION * head),
            Pt(mid.x, mid.y + (1 - Spec.EYE_FRACTION) * head),
        )
    }

    /** Returns (marks, faces found). Runs on a shrunken copy so it stays fast. */
    fun auto(src: Bitmap): Pair<Marks, Int> {
        val longest = maxOf(src.width, src.height)
        val k = if (longest > 1000) 1000f / longest else 1f
        var w = maxOf((src.width * k).toInt(), 2)
        if (w % 2 == 1) w -= 1 // FaceDetector needs an even width
        val h = maxOf((src.height * k).toInt(), 2)
        val small = Bitmap.createScaledBitmap(src, w, h, true).copy(Bitmap.Config.RGB_565, false)
        val found = arrayOfNulls<FaceDetector.Face>(4)
        val n = runCatching { FaceDetector(w, h, found.size).findFaces(small, found) }.getOrDefault(0)
        small.recycle()
        val faces = found.take(n).filterNotNull().sortedByDescending { it.eyesDistance() }
        val sx = src.width.toFloat() / w
        val sy = src.height.toFloat() / h
        val best = faces.firstOrNull() ?: return Marks.guess(src.width, src.height) to 0
        val p = PointF()
        best.getMidPoint(p)
        val m = marksFromEyes(Pt(p.x * sx, p.y * sy), best.eyesDistance() * sx)
        return m.clamped(src.width, src.height) to faces.size
    }
}
