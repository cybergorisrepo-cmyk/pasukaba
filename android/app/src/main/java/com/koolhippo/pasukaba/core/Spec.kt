// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.core

/**
 * Photo sizes for passports, visas and IDs, in millimetres. Kept identical to
 * core/src/spec.rs (a unit test compares both against core-generated numbers).
 */
data class Digital(val minW: Int, val maxW: Int, val maxBytes: Long)

data class Spec(
    val id: String,
    val name: String,
    val country: String,
    val widthMm: Float,
    val heightMm: Float,
    val headMinMm: Float,
    val headMaxMm: Float,
    val eyesFromBottomMm: Pair<Float, Float>?,
    val digital: Digital?,
    val rulesUrl: String,
) {
    val headTargetMm: Float get() = (headMinMm + headMaxMm) / 2f

    /** Gap above the head: eyes in the middle of the allowed band, or 30% of the spare height. */
    val crownTopMm: Float
        get() {
            val head = headTargetMm
            val e = eyesFromBottomMm
            return if (e != null) {
                val eyesFromTop = heightMm - (e.first + e.second) / 2f
                maxOf(eyesFromTop - EYE_FRACTION * head, 0.5f)
            } else {
                maxOf((heightMm - head) * 0.3f, 0.5f)
            }
        }

    fun pixels(dpi: Float): Pair<Int, Int> = mmToPx(widthMm, dpi) to mmToPx(heightMm, dpi)

    companion object {
        const val EYE_FRACTION = 0.45f
        const val MM_PER_INCH = 25.4f
        private const val INCH = MM_PER_INCH

        fun mmToPx(mm: Float, dpi: Float): Int = maxOf(Math.round(mm / MM_PER_INCH * dpi), 1)

        fun byId(id: String?): Spec? = ALL.firstOrNull { it.id == id }

        val ALL: List<Spec> = listOf(
            Spec("us-passport", "U.S. passport (2 × 2 in)", "US", 2 * INCH, 2 * INCH, 1 * INCH, 1.375f * INCH,
                1.125f * INCH to 1.375f * INCH, Digital(600, 1200, 10_000_000),
                "https://travel.state.gov/content/travel/en/passports/how-apply/photos.html"),
            Spec("us-visa", "U.S. visa (2 × 2 in)", "US", 2 * INCH, 2 * INCH, 1 * INCH, 1.375f * INCH,
                1.125f * INCH to 1.375f * INCH, Digital(600, 1200, 240L * 1024),
                "https://travel.state.gov/content/travel/en/us-visas/visa-information-resources/photos.html"),
            Spec("ca-passport", "Canada passport (50 × 70 mm)", "CA", 50f, 70f, 31f, 36f, null, null,
                "https://www.canada.ca/en/immigration-refugees-citizenship/services/canadian-passports/photos.html"),
            Spec("uk-passport", "UK passport (35 × 45 mm)", "GB", 35f, 45f, 29f, 34f, null, Digital(600, 0, 10_000_000),
                "https://www.gov.uk/photos-for-passports"),
            Spec("eu-schengen", "EU / Schengen (35 × 45 mm)", "EU", 35f, 45f, 32f, 36f, null, null,
                "https://www.icao.int/Security/FAL/TRIP/Pages/Publications.aspx"),
            Spec("au-passport", "Australia passport (35 × 45 mm)", "AU", 35f, 45f, 32f, 36f, null, null,
                "https://www.passports.gov.au/getting-passport-how-it-works/photo-guidelines"),
            Spec("jp-passport", "Japan passport (35 × 45 mm)", "JP", 35f, 45f, 32f, 36f, null, null,
                "https://www.mofa.go.jp/mofaj/toko/passport/ic_photo.html"),
            Spec("cn-visa", "China visa (33 × 48 mm)", "CN", 33f, 48f, 28f, 33f, null, null,
                "https://www.visaforchina.cn/"),
            Spec("id-35x45", "Other ID photo (35 × 45 mm)", "", 35f, 45f, 32f, 36f, null, null, ""),
            Spec("id-2x2", "Other ID photo (2 × 2 in)", "", 2 * INCH, 2 * INCH, 1 * INCH, 1.375f * INCH, null, null, ""),
        )
    }
}
