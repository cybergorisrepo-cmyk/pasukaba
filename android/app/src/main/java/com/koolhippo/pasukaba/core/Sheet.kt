// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

import kotlin.math.floor

/** Same paper sizes and layout rules as core/src/sheet.rs. */
enum class Paper(val label: String, val wMm: Float, val hMm: Float) {
    In4x6("4 × 6 in", 4 * 25.4f, 6 * 25.4f),
    Cm10x15("10 × 15 cm", 100f, 150f),
    In5x7("5 × 7 in", 5 * 25.4f, 7 * 25.4f),
    Letter("Letter", 8.5f * 25.4f, 11 * 25.4f),
    A4("A4", 210f, 297f);

    companion object {
        fun defaultFor(spec: Spec): Paper = when (spec.country) {
            "US", "CA", "" -> In4x6
            else -> Cm10x15
        }
    }
}

const val MARGIN_MM = 4f
const val GAP_MM = 3f
const val RULER_MM = 9f

data class Plan(
    val pageW: Float,
    val pageH: Float,
    val slots: List<Pair<Float, Float>>,
    val photoW: Float,
    val photoH: Float,
    val ruler: Pair<Float, Float>?,
)

fun plan(spec: Spec, paper: Paper, maxCopies: Int): Plan {
    val w = spec.widthMm
    val h = spec.heightMm
    fun fit(avail: Float, item: Float) = maxOf(floor((avail + GAP_MM) / (item + GAP_MM)).toInt(), 0)
    val options = listOf(paper.wMm to paper.hMm, paper.hMm to paper.wMm).map { (a, b) ->
        listOf(a, b, fit(a - 2 * MARGIN_MM, w).toFloat(), fit(b - 2 * MARGIN_MM - RULER_MM, h).toFloat())
    }
    val best = if (options[1][2] * options[1][3] > options[0][2] * options[0][3]) options[1] else options[0]
    val pageW = best[0]
    val pageH = best[1]
    val cols = best[2].toInt()
    val rows = best[3].toInt()
    val n = minOf(cols * rows, maxOf(maxCopies, 1))
    val usedRows = if (cols == 0) 0 else (n + cols - 1) / cols
    val usedCols = minOf(cols, n)
    val gridW = usedCols * w + maxOf(usedCols - 1, 0) * GAP_MM
    val gridH = usedRows * h + maxOf(usedRows - 1, 0) * GAP_MM
    val x0 = (pageW - gridW) / 2f
    val y0 = ((pageH - RULER_MM) - gridH) / 2f
    val slots = (0 until n).map { i ->
        val r = i / maxOf(cols, 1)
        val c = i % maxOf(cols, 1)
        (x0 + c * (w + GAP_MM)) to (y0 + r * (h + GAP_MM))
    }
    val rulerY = pageH - MARGIN_MM - RULER_MM + 1f
    return Plan(pageW, pageH, slots, w, h, if (pageW - 2 * MARGIN_MM >= 60f) (MARGIN_MM + 1f) to rulerY else null)
}
