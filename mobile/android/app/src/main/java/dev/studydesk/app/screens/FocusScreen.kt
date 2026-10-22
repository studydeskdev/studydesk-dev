package dev.studydesk.app.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.HEATMAP_WEEKS
import dev.studydesk.app.focus.FocusSettings
import dev.studydesk.app.focus.Phase
import dev.studydesk.app.focus.TimerSnapshot
import dev.studydesk.app.heatmapStart
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.Chip
import dev.studydesk.app.ui.Field
import dev.studydesk.app.ui.Figure
import dev.studydesk.app.ui.FormSheet
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.GeistMono
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.ProgressBar
import dev.studydesk.app.ui.Ring
import dev.studydesk.app.ui.SectionTitle
import dev.studydesk.app.ui.SettingRow
import dev.studydesk.app.ui.Toggle
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import kotlinx.coroutines.delay
import kotlin.math.ceil

/**
 * Focus. [clock] gives the time to draw the timer at; tests pass a fixed
 * one.
 */
@Composable
fun FocusScreen(
    data: AppData,
    timer: TimerSnapshot,
    actions: Actions,
    clock: () -> Long = System::currentTimeMillis,
) {
    var settingsOpen by remember { mutableStateOf(false) }
    PageHeader("Focus") {
        PillButton("Settings", { settingsOpen = true }, style = ButtonStyle.Secondary, small = true)
    }

    Field(
        data.subject,
        actions::setSubject,
        "What are you working on?",
        Modifier.fillMaxWidth(),
    )
    val typed = data.subject.trim().lowercase()
    val picks = data.subjects.filter { it.lowercase() != typed && it.lowercase().startsWith(typed) }.take(6)
    if (picks.isNotEmpty()) {
        Spacer(Modifier.height(6.dp))
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            // Outlined, so they read as things to tap.
            picks.forEach { subject -> Chip(subject, true) { actions.setSubject(subject) } }
        }
    }
    Spacer(Modifier.height(Gap))
    TimerRing(timer, clock)
    Spacer(Modifier.height(Gap))
    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp, Alignment.CenterHorizontally)) {
        PillButton(if (timer.running) "Pause" else "Start", actions::toggleTimer, style = ButtonStyle.Accent, modifier = Modifier.width(128.dp))
        PillButton("Reset", actions::resetTimer, style = ButtonStyle.Secondary)
        PillButton("Skip", actions::skipPhase, style = ButtonStyle.Secondary)
    }
    Spacer(Modifier.height(Gap))
    Stats(data)
    Spacer(Modifier.height(12.dp))
    Card { Heatmap(data) }
    Spacer(Modifier.height(Gap))

    if (settingsOpen) {
        FocusSettingsSheet(data.focus, actions) { settingsOpen = false }
    }
}

@Composable
private fun TimerRing(timer: TimerSnapshot, clock: () -> Long) {
    var now by remember { mutableLongStateOf(clock()) }
    LaunchedEffect(timer) {
        now = clock()
        while (timer.running) {
            delay(250)
            now = clock()
        }
    }
    val colour = if (timer.phase == Phase.Work) palette.accent else palette.free
    Box(Modifier.fillMaxWidth(), contentAlignment = Alignment.Center) {
        Ring(timer.progress(now), colour, 260.dp, 8.dp) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                Text(
                    Format.clock(timer.remaining(now)),
                    style = TextStyle(fontFamily = GeistMono, fontSize = 56.sp),
                    color = palette.ink,
                )
                Text(timer.phase.label, style = Type.label, color = colour)
            }
        }
    }
}

@Composable
private fun Stats(data: AppData) {
    val goal = data.focus.dailyGoal.coerceAtLeast(1)
    Card {
        Row {
            Figure("Today", Format.minutes(data.todayMinutes), Modifier.weight(1f))
            Figure("Last 7 days", Format.minutes(data.weekMinutes), Modifier.weight(1f))
            Figure("Streak", if (data.streak == 1) "1 day" else "${data.streak} days", Modifier.weight(1f))
        }
        Spacer(Modifier.height(14.dp))
        val reached = data.todayMinutes >= goal
        ProgressBar(data.todayMinutes.toFloat() / goal, if (reached) palette.free else palette.accent)
        Spacer(Modifier.height(4.dp))
        Text(
            if (reached) "Daily goal of $goal min reached" else "${goal - data.todayMinutes} min to go to the daily goal of $goal min",
            style = Type.caption,
            color = palette.inkSoft,
        )
        if (data.weekBySubject.isNotEmpty()) {
            Spacer(Modifier.height(Gap))
            SectionTitle("By subject")
            val most = data.weekBySubject.maxOf { it.minutes.toInt() }.coerceAtLeast(1)
            data.weekBySubject.forEach { row ->
                Row(Modifier.fillMaxWidth().padding(vertical = 5.dp), verticalAlignment = Alignment.CenterVertically) {
                    Text(
                        row.subject.ifEmpty { "No subject" },
                        style = Type.body,
                        color = palette.ink,
                        maxLines = 1,
                        overflow = androidx.compose.ui.text.style.TextOverflow.Ellipsis,
                        modifier = Modifier.width(120.dp).padding(end = 8.dp),
                    )
                    ProgressBar(row.minutes.toFloat() / most, palette.accent, Modifier.weight(1f))
                    Text(
                        Format.minutes(row.minutes.toInt()),
                        style = Type.caption,
                        color = palette.inkSoft,
                        modifier = Modifier.width(64.dp).padding(start = 8.dp),
                    )
                }
            }
        }
    }
}

/** Focus per day for half a year, a column a week, Monday on top. */
@Composable
private fun Heatmap(data: AppData) {
    val today = data.now.toLocalDate()
    val start = heatmapStart(today)
    val byDay = data.days.associate { Format.day(it.day) to it.minutes.toInt() }
    val total = byDay.values.sum()
    val goal = data.focus.dailyGoal.coerceAtLeast(1)
    val accent = palette.accent
    val empty = palette.ink.copy(alpha = 0.07f)
    val outline = palette.inkSoft

    SectionTitle("Last six months") {
        Text("${total / 60} h in all", style = Type.caption, color = palette.inkSoft)
    }
    Canvas(Modifier.fillMaxWidth().height(116.dp)) {
        val gap = 3.dp.toPx()
        val cell = ((size.width - gap * (HEATMAP_WEEKS - 1)) / HEATMAP_WEEKS).coerceAtMost((size.height - gap * 6) / 7)
        val left = (size.width - (cell * HEATMAP_WEEKS + gap * (HEATMAP_WEEKS - 1))) / 2
        for (week in 0 until HEATMAP_WEEKS) {
            for (row in 0 until 7) {
                val day = start.plusWeeks(week).plusDays(row.toLong())
                if (day.isAfter(today)) break
                val minutes = byDay[day] ?: 0
                val colour = if (minutes == 0) {
                    empty
                } else {
                    // Four steps, from a quarter of the goal to all of it.
                    val step = ceil(minutes.toFloat() / goal * 4).coerceIn(1f, 4f)
                    accent.copy(alpha = 0.25f * step)
                }
                val topLeft = Offset(left + week * (cell + gap), row * (cell + gap))
                drawRoundRect(colour, topLeft, Size(cell, cell), CornerRadius(cell * 0.22f))
                if (day == today) {
                    drawRoundRect(
                        outline,
                        topLeft,
                        Size(cell, cell),
                        CornerRadius(cell * 0.22f),
                        style = androidx.compose.ui.graphics.drawscope.Stroke(1.dp.toPx()),
                    )
                }
            }
        }
    }
}

@Composable
private fun FocusSettingsSheet(initial: FocusSettings, actions: Actions, close: () -> Unit) {
    var settings by remember { mutableStateOf(initial) }
    FormSheet("Focus settings", "Save", null, { actions.saveFocus(settings); close() }, close) {
        MinutesSlider("Focus", settings.workMinutes, 5..90) { settings = settings.copy(workMinutes = it) }
        MinutesSlider("Short break", settings.shortMinutes, 1..30) { settings = settings.copy(shortMinutes = it) }
        MinutesSlider("Long break", settings.longMinutes, 5..60) { settings = settings.copy(longMinutes = it) }
        MinutesSlider("Focus rounds before a long break", settings.cycle, 1..12, unit = "") {
            settings = settings.copy(cycle = it)
        }
        MinutesSlider("Daily goal", settings.dailyGoal, 10..480, step = 10) { settings = settings.copy(dailyGoal = it) }
        SettingRow("Start the next phase automatically") {
            Toggle(settings.autoStart) { settings = settings.copy(autoStart = it) }
        }
    }
}

@Composable
private fun MinutesSlider(label: String, value: Int, range: IntRange, step: Int = 1, unit: String = " min", change: (Int) -> Unit) {
    Column {
        Row {
            Text(label, style = Type.body, color = palette.ink, modifier = Modifier.weight(1f))
            Text("$value$unit", style = Type.mono, color = palette.inkSoft)
        }
        Slider(
            value = value.toFloat(),
            onValueChange = { change((it / step).toInt() * step) },
            valueRange = range.first.toFloat()..range.last.toFloat(),
            colors = SliderDefaults.colors(
                thumbColor = palette.accent,
                activeTrackColor = palette.accent,
                inactiveTrackColor = palette.ink.copy(alpha = 0.12f),
            ),
        )
    }
}
