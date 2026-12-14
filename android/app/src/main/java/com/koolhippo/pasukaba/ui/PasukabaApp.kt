// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.ui

import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.gestures.detectDragGestures
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CardDefaults
import androidx.compose.material3.Checkbox
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Scaffold
import androidx.compose.material3.SnackbarHost
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalResources
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.FileProvider
import androidx.lifecycle.viewmodel.compose.viewModel
import com.koolhippo.pasukaba.BuildConfig
import com.koolhippo.pasukaba.R
import com.koolhippo.pasukaba.core.Check
import com.koolhippo.pasukaba.core.CheckId
import com.koolhippo.pasukaba.core.Level
import com.koolhippo.pasukaba.core.Marks
import com.koolhippo.pasukaba.core.Paper
import com.koolhippo.pasukaba.core.Pt
import com.koolhippo.pasukaba.core.Spec
import com.koolhippo.pasukaba.core.guides
import com.koolhippo.pasukaba.core.plan
import com.koolhippo.pasukaba.core.worst
import kotlinx.coroutines.launch
import java.io.File
import kotlin.math.hypot

@Composable
fun PasukabaApp(incoming: Uri?, consumed: () -> Unit) {
    PasukabaTheme {
        val vm: PhotoModel = viewModel()
        val ctx = LocalContext.current
        val res = LocalResources.current
        val snack = remember { SnackbarHostState() }
        val scope = rememberCoroutineScope()
        var showSettings by rememberSaveable { mutableStateOf(false) }
        var dialog by rememberSaveable { mutableStateOf<String?>(null) }
        var cameraUri by rememberSaveable { mutableStateOf<Uri?>(null) }

        LaunchedEffect(incoming) {
            if (incoming != null) {
                vm.open(incoming)
                consumed()
            }
        }
        LaunchedEffect(vm.problem) {
            vm.problem?.let {
                snack.showSnackbar(res.getString(it))
                vm.problem = null
            }
        }
        LaunchedEffect(Unit) {
            val f = File(ctx.filesDir, "last-crash.txt")
            if (f.exists()) {
                f.delete()
                snack.showSnackbar(res.getString(R.string.crash_note))
            }
        }

        val pick = rememberLauncherForActivityResult(ActivityResultContracts.PickVisualMedia()) { uri ->
            if (uri != null) vm.open(uri)
        }
        val camera = rememberLauncherForActivityResult(ActivityResultContracts.TakePicture()) { ok ->
            val u = cameraUri
            if (ok && u != null) vm.open(u)
        }
        val saveJpeg = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("image/jpeg")) { uri ->
            if (uri != null) scope.launch {
                val ok = vm.digitalJpeg()?.let { write(ctx, uri, it) } ?: false
                snack.showSnackbar(res.getString(if (ok) R.string.saved else R.string.e_save))
            }
        }
        val savePdf = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/pdf")) { uri ->
            if (uri != null) scope.launch {
                val ok = vm.sheetPdf(res.getString(R.string.ruler_note))?.let { write(ctx, uri, it) } ?: false
                snack.showSnackbar(res.getString(if (ok) R.string.saved else R.string.e_save))
            }
        }

        fun takePhoto() {
            val dir = File(ctx.cacheDir, "camera").apply { mkdirs() }
            dir.listFiles()?.forEach { it.delete() }
            val f = File(dir, "photo-${System.currentTimeMillis()}.jpg")
            val u = FileProvider.getUriForFile(ctx, "${BuildConfig.APPLICATION_ID}.files", f)
            cameraUri = u
            try {
                camera.launch(u)
            } catch (_: ActivityNotFoundException) {
                scope.launch { snack.showSnackbar(res.getString(R.string.no_camera)) }
            }
        }

        Scaffold(
            snackbarHost = { SnackbarHost(snack) },
            containerColor = MaterialTheme.colorScheme.background,
        ) { pad ->
            Column(
                Modifier
                    .fillMaxSize()
                    .padding(pad)
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 16.dp, vertical = 10.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                TopBar(onSettings = { showSettings = true })
                SpecPicker(vm.spec) { vm.chooseSpec(it) }
                when {
                    vm.loading -> Panel {
                        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
                            CircularProgressIndicator()
                            Spacer(Modifier.height(8.dp))
                            Text(stringResource(R.string.finding_face))
                        }
                    }
                    vm.bitmap == null -> Welcome(
                        onCamera = { takePhoto() },
                        onPick = { pick.launch(PickVisualMediaRequest(ActivityResultContracts.PickVisualMedia.ImageOnly)) },
                    )
                    else -> Editor(
                        vm = vm,
                        onSavePhoto = { saveJpeg.launch("passport-photo-${vm.spec.id}.jpg") },
                        onSharePhoto = {
                            scope.launch { vm.digitalJpeg()?.let { share(ctx, it, "passport-photo-${vm.spec.id}.jpg", "image/jpeg") } }
                        },
                        onSaveSheet = { savePdf.launch("passport-photos-${vm.spec.id}.pdf") },
                        onShareSheet = {
                            scope.launch {
                                vm.sheetPdf(res.getString(R.string.ruler_note))?.let {
                                    share(ctx, it, "passport-photos-${vm.spec.id}.pdf", "application/pdf")
                                }
                            }
                        },
                    )
                }
                Spacer(Modifier.height(24.dp))
            }
        }

        if (showSettings) SettingsDialog(
            onDismiss = { showSettings = false },
            onOpen = { dialog = it; showSettings = false },
        )
        when (dialog) {
            "tips" -> InfoDialog(stringResource(R.string.tips_menu), { dialog = null }) { TipsList() }
            "about" -> InfoDialog(stringResource(R.string.about), { dialog = null }) {
                Text(stringResource(R.string.about_text))
                Spacer(Modifier.height(8.dp))
                Text("v${BuildConfig.VERSION_NAME} · © 2026 KoolHippo LLC", style = MaterialTheme.typography.bodySmall)
            }
            "licenses" -> InfoDialog(stringResource(R.string.licenses), { dialog = null }) {
                val res = LocalResources.current
                val text = remember { res.openRawResource(R.raw.licenses).bufferedReader().use { it.readText() } }
                Text(text, fontSize = 11.sp)
            }
        }
    }
}

@Composable
private fun TopBar(onSettings: () -> Unit) {
    Row(Modifier.fillMaxWidth().safeDrawingPadding(), verticalAlignment = Alignment.CenterVertically) {
        Image(painterResource(R.mipmap.ic_launcher_foreground), null, Modifier.size(52.dp))
        Column(Modifier.weight(1f)) {
            Text("Pasukaba", color = Blue, fontSize = 24.sp, fontWeight = FontWeight.Bold)
            Text(stringResource(R.string.tagline), style = MaterialTheme.typography.bodySmall,
                color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
        TextButton(onClick = onSettings) { Text(stringResource(R.string.settings)) }
    }
}

@Composable
private fun SpecPicker(spec: Spec, onPick: (Spec) -> Unit) {
    var open by remember { mutableStateOf(false) }
    val lang = LocalResources.current.configuration.locales[0].language
    Column {
        Text(stringResource(R.string.doc_type), style = MaterialTheme.typography.labelLarge,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
        Box {
            OutlinedButton(onClick = { open = true }, modifier = Modifier.fillMaxWidth()) {
                Text(specName(lang, spec), Modifier.weight(1f), fontWeight = FontWeight.SemiBold)
                Text("▾")
            }
            DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                Spec.ALL.forEach { s ->
                    DropdownMenuItem(text = { Text(specName(lang, s)) }, onClick = { open = false; onPick(s) })
                }
            }
        }
    }
}

@Composable
private fun Panel(content: @Composable ColumnScope.() -> Unit) {
    Card(
        Modifier.fillMaxWidth(),
        shape = RoundedCornerShape(18.dp),
        colors = CardDefaults.cardColors(containerColor = MaterialTheme.colorScheme.surface),
        elevation = CardDefaults.cardElevation(defaultElevation = 1.dp),
    ) { Column(Modifier.padding(16.dp)) { content() } }
}

@Composable
private fun Title(text: String) {
    Text(text, color = Blue, fontSize = 19.sp, fontWeight = FontWeight.Bold)
}

@Composable
private fun Welcome(onCamera: () -> Unit, onPick: () -> Unit) {
    Panel {
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
            Image(painterResource(R.mipmap.ic_launcher_foreground), null, Modifier.size(120.dp))
            Button(onClick = onCamera, modifier = Modifier.fillMaxWidth().height(52.dp)) {
                Text(stringResource(R.string.take_photo), fontSize = 17.sp)
            }
            Spacer(Modifier.height(8.dp))
            FilledTonalButton(onClick = onPick, modifier = Modifier.fillMaxWidth().height(48.dp)) {
                Text(stringResource(R.string.choose_photo))
            }
            Spacer(Modifier.height(10.dp))
            Text(stringResource(R.string.privacy_phone), color = GoodC, style = MaterialTheme.typography.bodyMedium)
        }
    }
    Panel {
        Title(stringResource(R.string.tips_title))
        Spacer(Modifier.height(6.dp))
        TipsList()
    }
}

@Composable
private fun TipsList() {
    val tips = listOf(
        R.string.tip_wall, R.string.tip_light, R.string.tip_camera, R.string.tip_face, R.string.tip_glasses,
        R.string.tip_filters, R.string.tip_shoulders, R.string.tip_recent, R.string.tip_baby,
    )
    Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
        tips.forEach { id ->
            Row {
                Box(Modifier.padding(top = 7.dp).size(7.dp).background(Blue, CircleShape))
                Spacer(Modifier.width(10.dp))
                Text(stringResource(id), style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}

private enum class Handle { Crown, Chin }

@Composable
private fun Editor(
    vm: PhotoModel,
    onSavePhoto: () -> Unit,
    onSharePhoto: () -> Unit,
    onSaveSheet: () -> Unit,
    onShareSheet: () -> Unit,
) {
    val bmp = vm.bitmap ?: return
    val marks = vm.marks ?: return
    val image = remember(bmp) { bmp.asImageBitmap() }
    val density = LocalDensity.current
    val grab = with(density) { 48.dp.toPx() }
    val topLabel = stringResource(R.string.top_of_head)
    val chinLabel = stringResource(R.string.chin)
    var dragging by remember { mutableStateOf<Handle?>(null) }
    var showGuides by rememberSaveable { mutableStateOf(true) }

    Panel {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) { Title(stringResource(R.string.your_photo)) }
            TextButton(onClick = { vm.resetMarks() }) { Text(stringResource(R.string.find_again)) }
        }
        Text(stringResource(R.string.drag_help), style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
        Spacer(Modifier.height(8.dp))
        Box(
            Modifier
                .fillMaxWidth()
                .aspectRatio(bmp.width.toFloat() / bmp.height)
                .semantics { contentDescription = "$topLabel / $chinLabel" },
        ) {
            Image(image, null, Modifier.fillMaxSize(), contentScale = ContentScale.FillBounds)
            Canvas(
                Modifier
                    .fillMaxSize()
                    .pointerInput(bmp) {
                        val k = size.width / bmp.width.toFloat()
                        detectDragGestures(
                            onDragStart = { pos ->
                                val m = vm.marks ?: return@detectDragGestures
                                val dc = hypot(pos.x - m.crown.x * k, pos.y - m.crown.y * k)
                                val dn = hypot(pos.x - m.chin.x * k, pos.y - m.chin.y * k)
                                dragging = when {
                                    minOf(dc, dn) > grab -> null
                                    dc <= dn -> Handle.Crown
                                    else -> Handle.Chin
                                }
                            },
                            onDragEnd = {
                                dragging = null
                                vm.marks?.let { vm.move(it, final = true) }
                            },
                            onDragCancel = { dragging = null },
                            onDrag = { change, delta ->
                                val h = dragging ?: return@detectDragGestures
                                change.consume()
                                val m = vm.marks ?: return@detectDragGestures
                                val d = Pt(delta.x / k, delta.y / k)
                                val moved = when (h) {
                                    Handle.Crown -> m.copy(crown = Pt(m.crown.x + d.x, m.crown.y + d.y))
                                    Handle.Chin -> m.copy(chin = Pt(m.chin.x + d.x, m.chin.y + d.y))
                                }
                                vm.move(moved, final = false)
                            },
                        )
                    },
            ) {
                val k = size.width / bmp.width
                fun o(p: Pt) = Offset(p.x * k, p.y * k)
                val layout = com.koolhippo.pasukaba.core.Layout(vm.spec, marks, 300f)
                val cs = layout.corners().map(::o)
                for (i in 0 until 4) {
                    drawLine(Color.White, cs[i], cs[(i + 1) % 4], strokeWidth = 4f)
                    drawLine(Color(0xCC14203C), cs[i], cs[(i + 1) % 4], strokeWidth = 2f)
                }
                val crown = o(marks.crown)
                val chin = o(marks.chin)
                val len = maxOf(hypot(chin.x - crown.x, chin.y - crown.y), 1f)
                val ax = Offset((chin.x - crown.x) / len, (chin.y - crown.y) / len)
                val across = Offset(-ax.y, ax.x) * maxOf(len * 0.42f, 40f)
                for ((p, c) in listOf(crown to CrownC, chin to ChinC)) {
                    drawLine(Color.White, p - across, p + across, strokeWidth = 7f)
                    drawLine(c, p - across, p + across, strokeWidth = 4f)
                    drawCircle(Color.White, 15.dp.toPx(), p)
                    drawCircle(c, 12.dp.toPx(), p)
                }
            }
        }
        Spacer(Modifier.height(6.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            LegendDot(CrownC, topLabel)
            LegendDot(ChinC, chinLabel)
        }
        TextButton(onClick = { vm.clear() }) { Text(stringResource(R.string.start_over)) }
    }

    Panel {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f)) { Title(stringResource(R.string.result)) }
            Checkbox(checked = showGuides, onCheckedChange = { showGuides = it })
            Text(stringResource(R.string.show_guides), style = MaterialTheme.typography.bodySmall)
        }
        vm.result?.let { r ->
            val img = remember(r) { r.asImageBitmap() }
            Box(
                Modifier
                    .fillMaxWidth(0.8f)
                    .align(Alignment.CenterHorizontally)
                    .aspectRatio(vm.spec.widthMm / vm.spec.heightMm),
            ) {
                Image(img, null, Modifier.fillMaxSize(), contentScale = ContentScale.FillBounds)
                if (showGuides) Canvas(Modifier.fillMaxSize()) {
                    val g = guides(vm.spec, 300f)
                    val hPx = vm.spec.pixels(300f).second.toFloat()
                    fun y(v: Float) = v / hPx * size.height
                    drawRect(Color(0x282F6FD6), Offset(0f, y(g.headMaxTop)),
                        androidx.compose.ui.geometry.Size(size.width, y(g.headMinTop) - y(g.headMaxTop)))
                    drawLine(CrownC, Offset(0f, y(g.crown)), Offset(size.width, y(g.crown)), 3f)
                    drawLine(ChinC, Offset(0f, y(g.chin)), Offset(size.width, y(g.chin)), 3f)
                    g.eyes?.let { (a, b) ->
                        drawRect(Color(0xA0C87814), Offset(0f, y(a)),
                            androidx.compose.ui.geometry.Size(size.width, y(b) - y(a)), style = Stroke(2f))
                    }
                }
            }
        }
    }

    Panel {
        Title(stringResource(R.string.checks_title))
        Spacer(Modifier.height(6.dp))
        val list = vm.checks.sortedByDescending { it.level }
        if (worst(list) == Level.Good) Badge(Level.Good, stringResource(R.string.all_good))
        list.forEach { c ->
            if (c.id == CheckId.FaceFound && worst(list) != Level.Good) return@forEach
            Badge(c.level, stringResource(checkText(c)))
        }
    }

    Panel {
        Button(onClick = onSavePhoto, modifier = Modifier.fillMaxWidth().height(50.dp)) {
            Text(stringResource(R.string.save_digital))
        }
        Text(stringResource(R.string.save_digital_help), style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
        TextButton(onClick = onSharePhoto) { Text(stringResource(R.string.share)) }
        Spacer(Modifier.height(6.dp))
        Title(stringResource(R.string.print_title))
        PaperRow(vm)
        Button(onClick = onSaveSheet, modifier = Modifier.fillMaxWidth().height(50.dp)) {
            Text(stringResource(R.string.save_pdf))
        }
        TextButton(onClick = onShareSheet) { Text(stringResource(R.string.share_sheet)) }
        Text(stringResource(R.string.print_help), style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
    }

    val ctx = LocalContext.current
    Panel {
        Text(stringResource(R.string.no_edit_note), style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
        Spacer(Modifier.height(4.dp))
        Text(stringResource(R.string.disclaimer), style = MaterialTheme.typography.bodySmall,
            color = MaterialTheme.colorScheme.onSurfaceVariant)
        if (vm.spec.rulesUrl.isNotEmpty()) {
            TextButton(onClick = { openLink(ctx, vm.spec.rulesUrl) }) { Text(stringResource(R.string.official_rules)) }
        }
    }
}

@Composable
private fun PaperRow(vm: PhotoModel) {
    var open by remember { mutableStateOf(false) }
    val maxFit = maxOf(plan(vm.spec, vm.paper, 999).slots.size, 1)
    val copies = minOf(vm.copies, maxFit)
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(stringResource(R.string.paper))
        Box {
            OutlinedButton(onClick = { open = true }) { Text(vm.paper.label) }
            DropdownMenu(expanded = open, onDismissRequest = { open = false }) {
                Paper.entries.forEach { p ->
                    DropdownMenuItem(text = { Text(p.label) }, onClick = { open = false; vm.paper = p; vm.copies = 99 })
                }
            }
        }
        Text(stringResource(R.string.copies))
        TextButton(onClick = { vm.copies = maxOf(copies - 1, 1) }, enabled = copies > 1) { Text("−") }
        Text("$copies", fontWeight = FontWeight.Bold)
        TextButton(onClick = { vm.copies = minOf(copies + 1, maxFit) }, enabled = copies < maxFit) { Text("+") }
    }
}

@Composable
private fun LegendDot(c: Color, label: String) {
    Row(verticalAlignment = Alignment.CenterVertically) {
        Box(Modifier.size(12.dp).background(c, CircleShape))
        Spacer(Modifier.width(6.dp))
        Text(label, style = MaterialTheme.typography.bodySmall)
    }
}

@Composable
private fun Badge(level: Level, text: String) {
    val (c, mark) = when (level) {
        Level.Good -> GoodC to "✓"
        Level.Warn -> WarnC to "!"
        Level.Fail -> FailC to "×"
    }
    Row(Modifier.padding(vertical = 3.dp)) {
        Surface(shape = CircleShape, color = c, modifier = Modifier.size(22.dp)) {
            Box(contentAlignment = Alignment.Center) { Text(mark, color = Color.White, fontWeight = FontWeight.Bold) }
        }
        Spacer(Modifier.width(10.dp))
        Text(text, color = c, style = MaterialTheme.typography.bodyMedium)
    }
}

private fun checkText(c: Check): Int = when (c.id) {
    CheckId.FaceFound -> R.string.c_face_found
    CheckId.NoFaceFound -> R.string.c_no_face
    CheckId.MoreThanOnePerson -> R.string.c_more_people
    CheckId.HeadCutOff -> R.string.c_cut_off
    CheckId.LowResolution -> R.string.c_low_res
    CheckId.VeryLowResolution -> R.string.c_very_low_res
    CheckId.HeadTilted -> R.string.c_tilted
    CheckId.BackgroundNotWhite -> R.string.c_bg_color
    CheckId.BackgroundBusy -> R.string.c_bg_busy
    CheckId.FaceTooDark -> R.string.c_dark
    CheckId.FaceTooBright -> R.string.c_bright
    CheckId.UnevenLight -> R.string.c_uneven
    CheckId.Blurry -> R.string.c_blurry
    CheckId.OlderThanSixMonths -> R.string.c_old
}

@Composable
private fun SettingsDialog(onDismiss: () -> Unit, onOpen: (String) -> Unit) {
    val ctx = LocalContext.current
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(stringResource(R.string.settings)) },
        text = {
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text(stringResource(R.string.feedback), fontWeight = FontWeight.Bold)
                Row {
                    TextButton(onClick = { feedback(ctx, true); onDismiss() }) { Text(stringResource(R.string.feedback_like)) }
                    TextButton(onClick = { feedback(ctx, false); onDismiss() }) { Text(stringResource(R.string.feedback_dislike)) }
                }
                TextButton(onClick = { onOpen("tips") }) { Text(stringResource(R.string.tips_menu)) }
                TextButton(onClick = { onOpen("about") }) { Text(stringResource(R.string.about)) }
                TextButton(onClick = { onOpen("licenses") }) { Text(stringResource(R.string.licenses)) }
                Text(stringResource(R.string.language_phone), style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        },
        confirmButton = { TextButton(onClick = onDismiss) { Text("OK") } },
    )
}

@Composable
private fun InfoDialog(title: String, onDismiss: () -> Unit, content: @Composable () -> Unit) {
    AlertDialog(
        onDismissRequest = onDismiss,
        title = { Text(title) },
        text = { Column(Modifier.verticalScroll(rememberScrollState())) { content() } },
        confirmButton = { TextButton(onClick = onDismiss) { Text("OK") } },
    )
}

/** Document names in the phone's language (sizes stay as written). */
fun specName(lang: String, s: Spec): String {
    val size = s.name.substring(s.name.indexOf('(').coerceAtLeast(0))
    val words = when (lang) {
        "es" -> Triple("Pasaporte", "Visado", "Otra foto de identificación")
        "fr" -> Triple("Passeport", "Visa", "Autre photo d'identité")
        "pt" -> Triple("Passaporte", "Visto", "Outra foto de documento")
        "de" -> Triple("Reisepass", "Visum", "Anderes Ausweisfoto")
        else -> return s.name
    }
    val prefix = s.id.substringBefore('-')
    val country = when (prefix) {
        "us" -> mapOf("es" to "EE. UU.", "fr" to "États-Unis", "pt" to "EUA", "de" to "USA")[lang]
        "ca" -> mapOf("es" to "Canadá", "fr" to "Canada", "pt" to "Canadá", "de" to "Kanada")[lang]
        "uk" -> mapOf("es" to "Reino Unido", "fr" to "Royaume-Uni", "pt" to "Reino Unido", "de" to "Vereinigtes Königreich")[lang]
        "eu" -> mapOf("es" to "UE / Schengen", "fr" to "UE / Schengen", "pt" to "UE / Schengen", "de" to "EU / Schengen")[lang]
        "au" -> mapOf("es" to "Australia", "fr" to "Australie", "pt" to "Austrália", "de" to "Australien")[lang]
        "jp" -> mapOf("es" to "Japón", "fr" to "Japon", "pt" to "Japão", "de" to "Japan")[lang]
        "cn" -> mapOf("es" to "China", "fr" to "Chine", "pt" to "China", "de" to "China")[lang]
        else -> null
    } ?: return "${words.third} $size"
    if (prefix == "eu") return "$country $size"
    val what = if (s.id.endsWith("visa")) words.second else words.first
    return "$what $country $size"
}

private fun write(ctx: Context, uri: Uri, bytes: ByteArray): Boolean = runCatching {
    ctx.contentResolver.openOutputStream(uri, "wt")?.use { it.write(bytes) } ?: error("no stream")
}.onFailure { Log.w(PhotoModel.TAG, "save failed: $it") }.isSuccess

private fun share(ctx: Context, bytes: ByteArray, name: String, mime: String) {
    runCatching {
        val dir = File(ctx.cacheDir, "share").apply { mkdirs() }
        dir.listFiles()?.forEach { it.delete() }
        val f = File(dir, name).apply { writeBytes(bytes) }
        val uri = FileProvider.getUriForFile(ctx, "${BuildConfig.APPLICATION_ID}.files", f)
        val send = Intent(Intent.ACTION_SEND).apply {
            type = mime
            putExtra(Intent.EXTRA_STREAM, uri)
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        ctx.startActivity(Intent.createChooser(send, null))
    }.onFailure { Log.w(PhotoModel.TAG, "share failed: $it") }
}

private fun openLink(ctx: Context, url: String) {
    runCatching { ctx.startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(url))) }
}

private fun feedback(ctx: Context, like: Boolean) {
    val subject = "Pasukaba ${BuildConfig.VERSION_NAME} (Android) feedback: " + if (like) "I like it" else "Something's wrong"
    val i = Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:koolhippollc@gmail.com")).apply {
        putExtra(Intent.EXTRA_SUBJECT, subject)
    }
    runCatching { ctx.startActivity(i) }
}
