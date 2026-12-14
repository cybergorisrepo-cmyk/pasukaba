// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import kotlin.math.abs
import kotlin.math.sqrt

/** Same checks and thresholds as core/src/checks.rs. Hints, not a guarantee. */
enum class Level { Good, Warn, Fail }

enum class CheckId {
    FaceFound, NoFaceFound, MoreThanOnePerson, HeadCutOff, LowResolution, VeryLowResolution,
    HeadTilted, BackgroundNotWhite, BackgroundBusy, FaceTooDark, FaceTooBright, UnevenLight,
    Blurry, OlderThanSixMonths,
}

data class Check(val id: CheckId, val level: Level)

fun runChecks(
    spec: Spec,
    c: Composed,
    faces: Int?,
    tiltDeg: Float,
    taken: String?,
    today: String?,
    dpi: Float,
): List<Check> {
    val out = mutableListOf<Check>()
    fun add(id: CheckId, l: Level) = out.add(Check(id, l))
    when (faces) {
        null -> {}
        0 -> add(CheckId.NoFaceFound, Level.Warn)
        1 -> add(CheckId.FaceFound, Level.Good)
        else -> add(CheckId.MoreThanOnePerson, Level.Warn)
    }
    if (c.outside > 0.004f) add(CheckId.HeadCutOff, Level.Fail)
    val density = c.layout.srcPerOut * dpi / 300f
    if (density < 0.5f) add(CheckId.VeryLowResolution, Level.Fail)
    else if (density < 0.85f) add(CheckId.LowResolution, Level.Warn)
    if (abs(tiltDeg) > 8f) add(CheckId.HeadTilted, Level.Warn)

    val img = c.image
    val w = img.w.toFloat()
    val h = img.h.toFloat()
    val bg = Stats()
    val cw = maxOf(w * 0.16f, 2f).toInt()
    val ch = maxOf(h * 0.22f, 2f).toInt()
    bg.addRect(img, 0, 0, cw, ch)
    bg.addRect(img, img.w - cw, 0, cw, ch)
    if (bg.n > 0 && c.outside < 0.05f) {
        if (bg.mean() < 175f || bg.saturation() > 32f) add(CheckId.BackgroundNotWhite, Level.Warn)
        if (bg.std() > 24f) add(CheckId.BackgroundBusy, Level.Warn)
    }
    val g = guides(spec, dpi)
    val head = g.chin - g.crown
    val fy0 = (g.crown + head * 0.30f).toInt()
    val fy1 = (g.chin - head * 0.15f).toInt()
    val half = (head * 0.24f).toInt()
    val cx = (w / 2f).toInt()
    if (fy1 > fy0 && half > 2 && cx > half && fy1 < img.h) {
        val left = Stats()
        val right = Stats()
        left.addRect(img, cx - half, fy0, half, fy1 - fy0)
        right.addRect(img, cx, fy0, half, fy1 - fy0)
        val mean = (left.mean() + right.mean()) / 2f
        if (mean < 70f) add(CheckId.FaceTooDark, Level.Warn)
        else if (mean > 232f) add(CheckId.FaceTooBright, Level.Warn)
        if (abs(left.mean() - right.mean()) > 38f) add(CheckId.UnevenLight, Level.Warn)
        if (density >= 0.5f && sharpness(img, cx - half, fy0, half * 2, fy1 - fy0) < 18f) add(CheckId.Blurry, Level.Warn)
    }
    if (taken != null && today != null) {
        val m = monthsBetween(taken, today)
        if (m != null && m >= 6) add(CheckId.OlderThanSixMonths, Level.Warn)
    }
    return out
}

fun worst(checks: List<Check>): Level = checks.maxOfOrNull { it.level } ?: Level.Good

/** Whole months between two "YYYY-MM-DD" dates (b after a), rounded down. */
fun monthsBetween(a: String, b: String): Int? {
    fun p(s: String): Triple<Int, Int, Int>? = runCatching {
        Triple(s.substring(0, 4).toInt(), s.substring(5, 7).toInt(), s.substring(8, 10).toInt())
    }.getOrNull()
    val (y1, m1, d1) = p(a) ?: return null
    val (y2, m2, d2) = p(b) ?: return null
    var m = (y2 - y1) * 12 + (m2 - m1)
    if (d2 < d1) m -= 1
    return m
}

private fun luma(c: Int): Double =
    0.299 * (c shr 16 and 0xff) + 0.587 * (c shr 8 and 0xff) + 0.114 * (c and 0xff)

private class Stats {
    var n = 0L
    var sum = 0.0
    var sum2 = 0.0
    var sat = 0.0
    fun addRect(img: Pixels, x0: Int, y0: Int, w: Int, h: Int) {
        for (y in maxOf(y0, 0) until minOf(y0 + h, img.h)) for (x in maxOf(x0, 0) until minOf(x0 + w, img.w)) {
            val c = img[x, y]
            val l = luma(c)
            n++
            sum += l
            sum2 += l * l
            val r = c shr 16 and 0xff
            val g = c shr 8 and 0xff
            val b = c and 0xff
            sat += (maxOf(r, g, b) - minOf(r, g, b)).toDouble()
        }
    }
    fun mean() = if (n == 0L) 0f else (sum / n).toFloat()
    fun std(): Float {
        if (n == 0L) return 0f
        val m = sum / n
        return sqrt(maxOf(sum2 / n - m * m, 0.0)).toFloat()
    }
    fun saturation() = if (n == 0L) 0f else (sat / n).toFloat()
}

private fun sharpness(img: Pixels, x0: Int, y0: Int, w: Int, h: Int): Float {
    var n = 0.0
    var s = 0.0
    var s2 = 0.0
    val x1 = minOf(x0 + w, img.w - 1)
    val y1 = minOf(y0 + h, img.h - 1)
    for (y in maxOf(y0, 1) until y1) for (x in maxOf(x0, 1) until x1) {
        val v = 4 * luma(img[x, y]) - luma(img[x - 1, y]) - luma(img[x + 1, y]) - luma(img[x, y - 1]) - luma(img[x, y + 1])
        n++
        s += v
        s2 += v * v
    }
    if (n == 0.0) return 0f
    val m = s / n
    return maxOf(s2 / n - m * m, 0.0).toFloat()
}
