// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import android.content.ContentResolver
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Matrix
import android.net.Uri
import androidx.exifinterface.media.ExifInterface

/** Opening photos the right way up, shrunk to a sensible size, with the date taken. */
object Load {
    private const val MAX_SIDE = 2400

    class Photo(val bitmap: Bitmap, val taken: String?)

    sealed class Problem : Exception() {
        class NotAPhoto : Problem()
        class TooSmall : Problem()
    }

    fun open(cr: ContentResolver, uri: Uri): Photo {
        val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
        cr.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, bounds) }
        if (bounds.outWidth <= 0 || bounds.outHeight <= 0) throw Problem.NotAPhoto()
        if (minOf(bounds.outWidth, bounds.outHeight) < 200) throw Problem.TooSmall()
        var sample = 1
        while (maxOf(bounds.outWidth, bounds.outHeight) / (sample * 2) >= MAX_SIDE) sample *= 2
        val opts = BitmapFactory.Options().apply { inSampleSize = sample; inPreferredConfig = Bitmap.Config.ARGB_8888 }
        val raw = cr.openInputStream(uri)?.use { BitmapFactory.decodeStream(it, null, opts) } ?: throw Problem.NotAPhoto()
        var orientation = ExifInterface.ORIENTATION_NORMAL
        var taken: String? = null
        runCatching {
            cr.openInputStream(uri)?.use { s ->
                val e = ExifInterface(s)
                orientation = e.getAttributeInt(ExifInterface.TAG_ORIENTATION, ExifInterface.ORIENTATION_NORMAL)
                taken = (e.getAttribute(ExifInterface.TAG_DATETIME_ORIGINAL) ?: e.getAttribute(ExifInterface.TAG_DATETIME))
                    ?.take(10)?.replace(':', '-')?.takeIf { Regex("""\d{4}-\d{2}-\d{2}""").matches(it) }
            }
        }
        val m = Matrix()
        when (orientation) {
            ExifInterface.ORIENTATION_ROTATE_90 -> m.postRotate(90f)
            ExifInterface.ORIENTATION_ROTATE_180 -> m.postRotate(180f)
            ExifInterface.ORIENTATION_ROTATE_270 -> m.postRotate(270f)
            ExifInterface.ORIENTATION_FLIP_HORIZONTAL -> m.postScale(-1f, 1f)
            ExifInterface.ORIENTATION_FLIP_VERTICAL -> m.postScale(1f, -1f)
            ExifInterface.ORIENTATION_TRANSPOSE -> { m.postRotate(90f); m.postScale(-1f, 1f) }
            ExifInterface.ORIENTATION_TRANSVERSE -> { m.postRotate(270f); m.postScale(-1f, 1f) }
        }
        val upright = if (m.isIdentity) raw else Bitmap.createBitmap(raw, 0, 0, raw.width, raw.height, m, true).also { raw.recycle() }
        return Photo(upright, taken)
    }
}
