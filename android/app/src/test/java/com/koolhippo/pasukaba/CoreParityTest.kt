// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba

import com.koolhippo.pasukaba.core.CheckId
import com.koolhippo.pasukaba.core.Level
import com.koolhippo.pasukaba.core.Marks
import com.koolhippo.pasukaba.core.Paper
import com.koolhippo.pasukaba.core.Pixels
import com.koolhippo.pasukaba.core.Pt
import com.koolhippo.pasukaba.core.Spec
import com.koolhippo.pasukaba.core.compose
import com.koolhippo.pasukaba.core.monthsBetween
import com.koolhippo.pasukaba.core.plan
import com.koolhippo.pasukaba.core.runChecks
import com.koolhippo.pasukaba.core.worst
import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The phone must make the same photos as the desktop: compare with numbers written by the Rust core. */
class CoreParityTest {
    private val lines: List<String> =
        javaClass.classLoader!!.getResourceAsStream("specs.txt")!!.bufferedReader().readLines()

    @Test
    fun specsMatchTheDesktopCore() {
        val rows = lines.filter { !it.startsWith("sheet ") }
        assertEquals(Spec.ALL.size, rows.size)
        for (row in rows) {
            val f = row.split(" ")
            val s = assertNotNull(Spec.byId(f[0])).let { Spec.byId(f[0])!! }
            assertEquals(f[0], f[1].toInt() to f[2].toInt(), s.pixels(300f))
            assertEquals(f[0], f[3].toFloat(), s.headTargetMm, 0.01f)
            assertEquals(f[0], f[4].toFloat(), s.crownTopMm, 0.01f)
            assertEquals(f[0], f[5].toFloat(), s.widthMm, 0.01f)
        }
    }

    @Test
    fun sheetsMatchTheDesktopCore() {
        val rows = lines.filter { it.startsWith("sheet ") }
        assertEquals(Spec.ALL.size * Paper.entries.size, rows.size)
        for (row in rows) {
            val f = row.split(" ")
            val s = Spec.byId(f[1])!!
            val paper = Paper.entries[f[2].toInt()]
            val p = plan(s, paper, 99)
            assertEquals("${s.id} $paper", f[3].toInt(), p.slots.size)
            assertEquals(f[4].toFloat(), p.pageW, 0.05f)
            assertEquals(f[5].toFloat(), p.pageH, 0.05f)
        }
    }

    @Test
    fun copiesStayOnThePage() {
        for (s in Spec.ALL) for (paper in Paper.entries) {
            val p = plan(s, paper, 99)
            assertTrue(p.slots.isNotEmpty())
            for ((x, y) in p.slots) {
                assertTrue(x >= 0f && y >= 0f)
                assertTrue(x + p.photoW <= p.pageW + 0.01f && y + p.photoH <= p.pageH + 0.01f)
            }
            assertTrue(plan(s, paper, 1).slots.size == 1)
        }
    }

    private fun studio(w: Int, h: Int): Pixels {
        // White wall, a mid-grey "head" oval, so checks see a clean background.
        val img = Pixels(w, h)
        for (y in 0 until h) for (x in 0 until w) {
            val dx = (x - w / 2f) / (w * 0.18f)
            val dy = (y - h * 0.42f) / (h * 0.24f)
            img[x, y] = if (dx * dx + dy * dy < 1f) 0xA07860 + ((x * 7 + y * 13) % 40) * 0x010101 else 0xF6F6F6
        }
        return img
    }

    @Test
    fun goodPhotoPassesAndHeadFillsTheFrame() {
        val img = studio(1600, 1600)
        val marks = Marks(Pt(800f, 1600 * 0.18f), Pt(800f, 1600 * 0.66f))
        val s = Spec.byId("us-passport")!!
        val c = compose(img, s, marks, 300f)
        assertEquals(600, c.image.w)
        assertEquals(0f, c.outside, 0.0001f)
        val checks = runChecks(s, c, 1, marks.tiltDeg, "2026:12:01", "2026-12-14", 300f)
        assertFalse(checks.toString(), checks.any { it.level == Level.Fail })
        assertFalse(checks.any { it.id == CheckId.BackgroundNotWhite })
    }

    @Test
    fun headTooCloseToTheEdgeIsCaught() {
        val img = studio(800, 800)
        val marks = Marks(Pt(400f, 5f), Pt(400f, 780f))
        val s = Spec.byId("us-passport")!!
        val c = compose(img, s, marks, 300f)
        val checks = runChecks(s, c, 1, 0f, null, null, 300f)
        assertTrue(checks.any { it.id == CheckId.HeadCutOff })
        assertEquals(Level.Fail, worst(checks))
    }

    @Test
    fun tiltAndAgeAreFlagged() {
        val m = Marks(Pt(500f, 100f), Pt(400f, 600f))
        assertTrue(kotlin.math.abs(m.tiltDeg) > 8f)
        assertEquals(6, monthsBetween("2026:06:14 10:00:00", "2026-12-14"))
        assertEquals(0, monthsBetween("2026:12:01", "2026-12-14"))
    }

    @Test
    fun marksNeverCollapse() {
        val m = Marks(Pt(10f, 10f), Pt(10f, 10f)).clamped(100, 100)
        assertTrue(m.headLen >= 8f)
    }

    @Test
    fun manifestAsksForNoInternet() {
        val manifest = listOf("src/main/AndroidManifest.xml", "app/src/main/AndroidManifest.xml")
            .map(::File).first { it.exists() }.readText()
        assertFalse(manifest.contains("android.permission.INTERNET"))
        assertFalse(manifest.contains("android.permission.CAMERA"))
        assertTrue(manifest.contains("android:allowBackup=\"false\""))
    }
}
