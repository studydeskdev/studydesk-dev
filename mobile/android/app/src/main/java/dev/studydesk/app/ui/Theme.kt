package dev.studydesk.app.ui

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.ExperimentalTextApi
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.studydesk.app.R

/**
 * The colours of one theme, the same as the desktop's Studydesk light and
 * dark: Vercel's greys and Apple's blue.
 */
@Immutable
data class Palette(
    val dark: Boolean,
    val background: Color,
    val surface: Color,
    val card: Color,
    val field: Color,
    val outline: Color,
    val accent: Color,
    val accentSoft: Color,
    val accentDeep: Color,
    val onAccent: Color,
    val ink: Color,
    val inkSoft: Color,
    val free: Color,
    val danger: Color,
    val warn: Color,
) {
    /** A faint wash of the text colour, for hover-like fills and tracks. */
    val wash: Color get() = ink.copy(alpha = 0.06f)
}

val LightPalette = Palette(
    dark = false,
    background = Color(0xFFFAFAFA),
    surface = Color(0xFFFFFFFF),
    card = Color(0xFFFFFFFF),
    field = Color(0xFFFFFFFF),
    outline = Color(0xFFEAEAEA),
    accent = Color(0xFF0071E3),
    accentSoft = Color(0xFFE8F1FD),
    accentDeep = Color(0xFF0058B0),
    onAccent = Color(0xFFFFFFFF),
    ink = Color(0xFF171717),
    inkSoft = Color(0xFF666666),
    free = Color(0xFF1F9D55),
    danger = Color(0xFFE5484D),
    warn = Color(0xFFD98E04),
)

val DarkPalette = Palette(
    dark = true,
    background = Color(0xFF000000),
    surface = Color(0xFF0A0A0A),
    card = Color(0xFF0A0A0A),
    field = Color(0xFF111111),
    outline = Color(0xFF262626),
    accent = Color(0xFF0A84FF),
    accentSoft = Color(0xFF0B2140),
    accentDeep = Color(0xFF52A8FF),
    onAccent = Color(0xFFFFFFFF),
    ink = Color(0xFFEDEDED),
    inkSoft = Color(0xFFA1A1A1),
    free = Color(0xFF30D158),
    danger = Color(0xFFFF6369),
    warn = Color(0xFFFFB224),
)

/** Colours for classes, the same as the desktop's swatches. */
val ClassColours = listOf("#0A84FF", "#30B158", "#FF9F0A", "#BF5AF2", "#FF375F", "#40C8E0")

/** The red exams and deadlines are drawn in. */
val ExamColour = Color(0xFFFF453A)

fun colourFromHex(hex: String): Color {
    val digits = hex.removePrefix("#")
    val value = digits.toLongOrNull(16) ?: return Color.Gray
    return if (digits.length == 6) Color(0xFF000000 or value) else Color.Gray
}

/** Which theme the person chose in Settings. */
enum class ThemeChoice(val id: String, val label: String) {
    System("system", "Match system"),
    Light("light", "Light"),
    Dark("dark", "Dark");

    companion object {
        fun fromId(id: String?): ThemeChoice = entries.firstOrNull { it.id == id } ?: System
    }
}

@OptIn(ExperimentalTextApi::class)
private fun geist(weight: Int) = Font(
    R.font.geist,
    weight = FontWeight(weight),
    variationSettings = FontVariation.Settings(FontVariation.weight(weight)),
)

/** Geist, Vercel's interface face, at the weights Studydesk uses. */
val Geist = FontFamily(geist(400), geist(500), geist(600), geist(700))

/** Geist Mono, for times, money and the timer: its figures keep their width. */
val GeistMono = FontFamily(Font(R.font.geist_mono))

/** The type scale, the same steps as the desktop. */
object Type {
    val pageTitle = TextStyle(fontFamily = Geist, fontWeight = FontWeight.SemiBold, fontSize = 28.sp, letterSpacing = (-0.5).sp)
    val title = TextStyle(fontFamily = Geist, fontWeight = FontWeight.SemiBold, fontSize = 20.sp)
    val section = TextStyle(fontFamily = Geist, fontWeight = FontWeight.SemiBold, fontSize = 15.sp)
    val body = TextStyle(fontFamily = Geist, fontWeight = FontWeight.Normal, fontSize = 15.sp)
    val label = TextStyle(fontFamily = Geist, fontWeight = FontWeight.Medium, fontSize = 14.sp)
    val caption = TextStyle(fontFamily = Geist, fontWeight = FontWeight.Normal, fontSize = 13.sp)
    val figure = TextStyle(fontFamily = Geist, fontWeight = FontWeight.SemiBold, fontSize = 26.sp)
    val mono = TextStyle(fontFamily = GeistMono, fontSize = 13.sp)
}

object Shape {
    val card = androidx.compose.foundation.shape.RoundedCornerShape(12.dp)
    val control = androidx.compose.foundation.shape.RoundedCornerShape(8.dp)
}

val LocalPalette = staticCompositionLocalOf { LightPalette }

/** The current palette. */
val palette: Palette
    @Composable get() = LocalPalette.current

@Composable
fun StudydeskTheme(choice: ThemeChoice = ThemeChoice.System, content: @Composable () -> Unit) {
    val dark = when (choice) {
        ThemeChoice.System -> isSystemInDarkTheme()
        ThemeChoice.Light -> false
        ThemeChoice.Dark -> true
    }
    val colours = if (dark) DarkPalette else LightPalette
    // Material's own widgets (pickers, sheets, text fields) in the same
    // colours.
    val scheme = if (dark) {
        darkColorScheme(
            primary = colours.accent,
            onPrimary = colours.onAccent,
            primaryContainer = colours.accentSoft,
            onPrimaryContainer = colours.accentDeep,
            secondaryContainer = colours.accentSoft,
            onSecondaryContainer = colours.accentDeep,
            background = colours.background,
            onBackground = colours.ink,
            surface = colours.surface,
            onSurface = colours.ink,
            surfaceVariant = colours.field,
            onSurfaceVariant = colours.inkSoft,
            surfaceContainer = colours.surface,
            surfaceContainerHigh = colours.surface,
            surfaceContainerHighest = colours.field,
            surfaceContainerLow = colours.surface,
            outline = colours.outline,
            outlineVariant = colours.outline,
            error = colours.danger,
        )
    } else {
        lightColorScheme(
            primary = colours.accent,
            onPrimary = colours.onAccent,
            primaryContainer = colours.accentSoft,
            onPrimaryContainer = colours.accentDeep,
            secondaryContainer = colours.accentSoft,
            onSecondaryContainer = colours.accentDeep,
            background = colours.background,
            onBackground = colours.ink,
            surface = colours.surface,
            onSurface = colours.ink,
            surfaceVariant = colours.field,
            onSurfaceVariant = colours.inkSoft,
            surfaceContainer = colours.surface,
            surfaceContainerHigh = colours.surface,
            surfaceContainerHighest = colours.field,
            surfaceContainerLow = colours.surface,
            outline = colours.outline,
            outlineVariant = colours.outline,
            error = colours.danger,
        )
    }
    val typography = MaterialTheme.typography.let { base ->
        base.copy(
            bodyLarge = base.bodyLarge.copy(fontFamily = Geist),
            bodyMedium = base.bodyMedium.copy(fontFamily = Geist),
            bodySmall = base.bodySmall.copy(fontFamily = Geist),
            labelLarge = base.labelLarge.copy(fontFamily = Geist),
            labelMedium = base.labelMedium.copy(fontFamily = Geist),
            labelSmall = base.labelSmall.copy(fontFamily = Geist),
            titleLarge = base.titleLarge.copy(fontFamily = Geist),
            titleMedium = base.titleMedium.copy(fontFamily = Geist),
            titleSmall = base.titleSmall.copy(fontFamily = Geist),
            headlineSmall = base.headlineSmall.copy(fontFamily = Geist),
            headlineMedium = base.headlineMedium.copy(fontFamily = Geist),
            headlineLarge = base.headlineLarge.copy(fontFamily = Geist),
        )
    }
    CompositionLocalProvider(LocalPalette provides colours) {
        MaterialTheme(colorScheme = scheme, typography = typography, content = content)
    }
}
