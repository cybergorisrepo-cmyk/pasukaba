// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Rect
import android.graphics.RectF
import android.graphics.Typeface
import android.graphics.pdf.PdfDocument
import java.io.ByteArrayOutputStream

/**
 * Files people take away. New files carry no EXIF, so no location or camera
 * data leaves with them.
 */
object Export {
    const val PRINT_DPI = 300f
    const val DIGITAL_DPI = 600f

    fun toBitmap(p: Pixels): Bitmap {
        val argb = IntArray(p.px.size) { p.px[it] or (0xff shl 24) }
        return Bitmap.createBitmap(argb, p.w, p.h, Bitmap.Config.ARGB_8888)
    }

    fun fromBitmap(b: Bitmap): Pixels {
        val p = Pixels(b.width, b.height)
        b.getPixels(p.px, 0, b.width, 0, 0, b.width, b.height)
        for (i in p.px.indices) p.px[i] = p.px[i] and 0xffffff
        return p
    }

    fun jpeg(b: Bitmap, quality: Int): ByteArray =
        ByteArrayOutputStream().also { b.compress(Bitmap.CompressFormat.JPEG, quality, it) }.toByteArray()

    /** Best-quality JPEG that fits in maxBytes (0 = no limit). */
    fun jpegFitting(b: Bitmap, maxBytes: Long): ByteArray {
        var q = 95
        while (true) {
            val bytes = jpeg(b, q)
            if (maxBytes == 0L || bytes.size <= maxBytes || q <= 40) return bytes
            q -= 5
        }
    }

    fun digitalDpi(spec: Spec): Float {
        var dpi = DIGITAL_DPI
        val d = spec.digital ?: return dpi
        fun wAt(x: Float) = spec.widthMm / Spec.MM_PER_INCH * x
        if (d.maxW > 0 && wAt(dpi) > d.maxW) dpi = d.maxW / spec.widthMm * Spec.MM_PER_INCH
        if (wAt(dpi) < d.minW) dpi = d.minW / spec.widthMm * Spec.MM_PER_INCH
        return dpi
    }

    fun digital(src: Pixels, spec: Spec, marks: Marks): ByteArray {
        val c = compose(src, spec, marks, digitalDpi(spec))
        val b = toBitmap(c.image)
        return jpegFitting(b, spec.digital?.maxBytes ?: 0L).also { b.recycle() }
    }

    /** The print sheet as a bitmap at 300 dpi. */
    fun sheet(src: Pixels, spec: Spec, marks: Marks, paper: Paper, copies: Int, rulerText: String): Pair<Bitmap, Plan> {
        val photo = toBitmap(compose(src, spec, marks, PRINT_DPI).image)
        val pl = plan(spec, paper, copies)
        fun px(mm: Float) = Spec.mmToPx(mm, PRINT_DPI)
        val page = Bitmap.createBitmap(px(pl.pageW), px(pl.pageH), Bitmap.Config.ARGB_8888)
        val cv = Canvas(page)
        cv.drawColor(Color.WHITE)
        val cut = Paint().apply { color = Color.rgb(190, 190, 190); style = Paint.Style.STROKE; strokeWidth = 1f }
        for ((x, y) in pl.slots) {
            val l = px(x)
            val t = px(y)
            cv.drawBitmap(photo, null, Rect(l, t, l + photo.width, t + photo.height), null)
            cv.drawRect(RectF(l - 1f, t - 1f, l + photo.width + 0.5f, t + photo.height + 0.5f), cut)
        }
        photo.recycle()
        pl.ruler?.let { (rx, ry) -> drawRuler(cv, px(rx).toFloat(), px(ry).toFloat(), page.width.toFloat(), rulerText) }
        return page to pl
    }

    private fun drawRuler(cv: Canvas, x: Float, y: Float, pageW: Float, text: String) {
        val ink = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = Color.rgb(70, 70, 80); strokeWidth = 2f }
        val k = PRINT_DPI / Spec.MM_PER_INCH
        val inch = PRINT_DPI
        val mm25 = 25f * k
        val tick = 1.6f * k
        cv.drawLine(x, y + tick, x + inch, y + tick, ink)
        cv.drawLine(x, y, x, y + 2 * tick, ink)
        cv.drawLine(x + inch, y, x + inch, y + 2 * tick, ink)
        val y2 = y + 3 * tick
        cv.drawLine(x, y2 + tick, x + mm25, y2 + tick, ink)
        cv.drawLine(x, y2, x, y2 + 2 * tick, ink)
        cv.drawLine(x + mm25, y2, x + mm25, y2 + 2 * tick, ink)
        for (i in 1..4) cv.drawLine(x + 5f * i * k, y2 + tick / 2, x + 5f * i * k, y2 + 1.5f * tick, ink)
        val tp = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = ink.color; textSize = 2.4f * k; typeface = Typeface.create(Typeface.DEFAULT, Typeface.BOLD)
        }
        cv.drawText("1 in", x + inch + 2 * k, y + tp.textSize, tp)
        cv.drawText("25 mm", x + inch + 2 * k, y2 + tp.textSize, tp)
        val nx = x + inch + 14 * k
        val room = pageW - nx - x
        while (tp.textSize > 1.5f * k && tp.measureText(text) > room) tp.textSize *= 0.92f
        cv.drawText(text, nx, y + tp.textSize, tp)
    }

    /** One PDF page of the sheet's exact physical size. */
    fun pdf(page: Bitmap, pl: Plan): ByteArray {
        val doc = PdfDocument()
        val wPt = Math.round(pl.pageW / Spec.MM_PER_INCH * 72f)
        val hPt = Math.round(pl.pageH / Spec.MM_PER_INCH * 72f)
        val p = doc.startPage(PdfDocument.PageInfo.Builder(wPt, hPt, 1).create())
        p.canvas.drawBitmap(page, null, RectF(0f, 0f, wPt.toFloat(), hPt.toFloat()), Paint(Paint.FILTER_BITMAP_FLAG))
        doc.finishPage(p)
        return ByteArrayOutputStream().also { doc.writeTo(it); doc.close() }.toByteArray()
    }
}
