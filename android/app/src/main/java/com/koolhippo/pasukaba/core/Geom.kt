// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import kotlin.math.atan2
import kotlin.math.floor
import kotlin.math.hypot
import kotlin.math.roundToInt

/** A point in source-photo pixels. */
data class Pt(val x: Float, val y: Float)

/** Top of the head (hair included) and bottom of the chin, in source pixels. */
data class Marks(val crown: Pt, val chin: Pt) {
    val headLen: Float get() = hypot(chin.x - crown.x, chin.y - crown.y)

    /** Degrees; 0 = upright. */
    val tiltDeg: Float
        get() = Math.toDegrees(atan2((crown.x - chin.x).toDouble(), (chin.y - crown.y).toDouble())).toFloat()

    fun clamped(w: Int, h: Int): Marks {
        fun c(p: Pt) = Pt(p.x.coerceIn(0f, w.toFloat()), p.y.coerceIn(0f, h.toFloat()))
        var m = Marks(c(crown), c(chin))
        if (m.headLen < 8f) {
            m = m.copy(chin = Pt(m.crown.x, minOf(m.crown.y + 8f, h.toFloat())))
            if (m.headLen < 8f) m = m.copy(crown = Pt(m.chin.x, maxOf(m.chin.y - 8f, 0f)))
        }
        return m
    }

    companion object {
        fun guess(w: Int, h: Int) = Marks(Pt(w / 2f, h * 0.18f), Pt(w / 2f, h * 0.63f))
    }
}

/** How a finished photo maps back into the source photo. */
class Layout(spec: Spec, marks: Marks, dpi: Float) {
    val outW: Int
    val outH: Int
    /** Source pixels per output pixel. */
    val srcPerOut: Float
    private val ox: Float
    private val oy: Float
    private val exX: Float
    private val exY: Float
    private val eyX: Float
    private val eyY: Float

    init {
        val (w, h) = spec.pixels(dpi)
        outW = w
        outH = h
        val pxPerMm = dpi / Spec.MM_PER_INCH
        val headOut = spec.headTargetMm * pxPerMm
        val topOut = spec.crownTopMm * pxPerMm
        val len = maxOf(marks.headLen, 1f)
        eyX = (marks.chin.x - marks.crown.x) / len
        eyY = (marks.chin.y - marks.crown.y) / len
        exX = eyY
        exY = -eyX
        srcPerOut = len / headOut
        val cu = outW / 2f
        val cv = topOut
        ox = marks.crown.x - (exX * cu + eyX * cv) * srcPerOut
        oy = marks.crown.y - (exY * cu + eyY * cv) * srcPerOut
    }

    fun toSrc(u: Float, v: Float): Pt {
        val su = u * srcPerOut
        val sv = v * srcPerOut
        return Pt(ox + exX * su + eyX * sv, oy + exY * su + eyY * sv)
    }

    fun corners(): List<Pt> {
        val w = outW.toFloat()
        val h = outH.toFloat()
        return listOf(toSrc(0f, 0f), toSrc(w, 0f), toSrc(w, h), toSrc(0f, h))
    }
}

/** An RGB picture as packed 0xRRGGBB ints (alpha ignored), so the maths runs in plain JVM tests. */
class Pixels(val w: Int, val h: Int, val px: IntArray = IntArray(w * h)) {
    operator fun get(x: Int, y: Int) = px[y * w + x]
    operator fun set(x: Int, y: Int, c: Int) {
        px[y * w + x] = c
    }
}

class Composed(val image: Pixels, val outside: Float, val layout: Layout)

/** Same resampling as the desktop core: bilinear, 2×2 supersampled when shrinking a lot. */
fun compose(src: Pixels, spec: Spec, marks: Marks, dpi: Float): Composed {
    val layout = Layout(spec, marks, dpi)
    val out = Pixels(layout.outW, layout.outH)
    val sw = src.w.toFloat()
    val sh = src.h.toFloat()
    val ss = if (layout.srcPerOut > 1.6f) {
        floatArrayOf(0.25f, 0.25f, 0.75f, 0.25f, 0.25f, 0.75f, 0.75f, 0.75f)
    } else {
        floatArrayOf(0.5f, 0.5f)
    }
    val n = ss.size / 2
    var outside = 0L
    val acc = FloatArray(3)
    for (v in 0 until layout.outH) {
        for (u in 0 until layout.outW) {
            acc[0] = 0f; acc[1] = 0f; acc[2] = 0f
            var miss = 0
            for (i in 0 until n) {
                val p = layout.toSrc(u + ss[2 * i], v + ss[2 * i + 1])
                if (p.x < 0f || p.y < 0f || p.x > sw || p.y > sh) {
                    miss++
                    acc[0] += 255f; acc[1] += 255f; acc[2] += 255f
                } else {
                    bilinear(src, p.x - 0.5f, p.y - 0.5f, acc)
                }
            }
            if (miss * 2 > n) outside++
            val r = (acc[0] / n).roundToInt().coerceIn(0, 255)
            val g = (acc[1] / n).roundToInt().coerceIn(0, 255)
            val b = (acc[2] / n).roundToInt().coerceIn(0, 255)
            out[u, v] = (r shl 16) or (g shl 8) or b
        }
    }
    val total = maxOf(layout.outW.toLong() * layout.outH, 1L)
    return Composed(out, outside.toFloat() / total, layout)
}

private fun bilinear(img: Pixels, x: Float, y: Float, acc: FloatArray) {
    val x0 = floor(x)
    val y0 = floor(y)
    val fx = x - x0
    val fy = y - y0
    val xi = x0.toInt()
    val yi = y0.toInt()
    fun get(xx: Int, yy: Int) = img[xx.coerceIn(0, img.w - 1), yy.coerceIn(0, img.h - 1)]
    val a = get(xi, yi)
    val b = get(xi + 1, yi)
    val c = get(xi, yi + 1)
    val d = get(xi + 1, yi + 1)
    for (ch in 0 until 3) {
        val sh = 16 - 8 * ch
        val av = (a shr sh and 0xff).toFloat()
        val bv = (b shr sh and 0xff).toFloat()
        val cv = (c shr sh and 0xff).toFloat()
        val dv = (d shr sh and 0xff).toFloat()
        val top = av + (bv - av) * fx
        val bot = cv + (dv - cv) * fx
        acc[ch] += top + (bot - top) * fy
    }
}

/** Output-pixel rows of the guide lines on a finished photo. */
class Guides(val crown: Float, val chin: Float, val headMinTop: Float, val headMaxTop: Float, val eyes: Pair<Float, Float>?)

fun guides(spec: Spec, dpi: Float): Guides {
    val k = dpi / Spec.MM_PER_INCH
    val top = spec.crownTopMm
    val chin = top + spec.headTargetMm
    return Guides(
        top * k, chin * k, (chin - spec.headMinMm) * k, (chin - spec.headMaxMm) * k,
        spec.eyesFromBottomMm?.let { (lo, hi) -> (spec.heightMm - hi) * k to (spec.heightMm - lo) * k },
    )
}
