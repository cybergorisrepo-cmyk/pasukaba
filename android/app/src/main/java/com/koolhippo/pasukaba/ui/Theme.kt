// Pasukaba - Copyright (C) 2026 KoolHippo LLC. Apache License 2.0.
package com.koolhippo.pasukaba.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color

val Blue = Color(0xFF2F6FD6)
val CrownC = Color(0xFF2F6FD6)
val ChinC = Color(0xFF1F9D6B)
val GoodC = Color(0xFF1F8A4C)
val WarnC = Color(0xFFB45309)
val FailC = Color(0xFFC0263A)

private val Light = lightColorScheme(
    primary = Blue, onPrimary = Color.White, background = Color(0xFFF3F7FF), surface = Color.White,
    onBackground = Color(0xFF1D2A4A), onSurface = Color(0xFF1D2A4A), surfaceVariant = Color(0xFFECF2FC),
    onSurfaceVariant = Color(0xFF5B6785), outline = Color(0xFFD9E4F7),
)
private val Dark = darkColorScheme(
    primary = Color(0xFF7FA8F0), onPrimary = Color(0xFF0B1A3A), background = Color(0xFF161B2B), surface = Color(0xFF22293E),
    onBackground = Color(0xFFE8EEFF), onSurface = Color(0xFFE8EEFF), surfaceVariant = Color(0xFF2C3550),
    onSurfaceVariant = Color(0xFFA9B4CF), outline = Color(0xFF36405C),
)

@Composable
fun PasukabaTheme(content: @Composable () -> Unit) {
    MaterialTheme(colorScheme = if (isSystemInDarkTheme()) Dark else Light, content = content)
}
