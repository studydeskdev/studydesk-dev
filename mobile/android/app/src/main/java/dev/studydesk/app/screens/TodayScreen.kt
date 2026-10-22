package dev.studydesk.app.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.focus.TimerSnapshot
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.Dot
import dev.studydesk.app.ui.ExamColour
import dev.studydesk.app.ui.Figure
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.ProgressBar
import dev.studydesk.app.ui.Ring
import dev.studydesk.app.ui.RoundCheck
import dev.studydesk.app.ui.SectionTitle
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.colourFromHex
import dev.studydesk.app.ui.palette
import dev.studydesk.core.BlockKind
import dev.studydesk.core.BlockRecord
import dev.studydesk.core.TaskGroup

private fun greeting(hour: Int) = when (hour) {
    in 5..11 -> "Good morning"
    in 12..17 -> "Good afternoon"
    else -> "Good evening"
}

private fun BlockRecord.colour() =
    if (kind == BlockKind.EXAM) ExamColour else colourFromHex(colour)

@Composable
fun TodayScreen(
    data: AppData,
    timer: TimerSnapshot,
    actions: Actions,
    openFocus: () -> Unit,
    openTasks: () -> Unit,
    openSpending: () -> Unit,
) {
    val now = data.now
    PageHeader(greeting(now.hour), Format.longDay(now.toLocalDate()))
    NextUp(data.upcoming, now)
    Spacer(Modifier.height(12.dp))
    TodaysClasses(data.upcoming, now)
    Spacer(Modifier.height(12.dp))
    FocusCard(data, timer, actions, openFocus)
    Spacer(Modifier.height(12.dp))
    DueSoon(data, actions, openTasks)
    Spacer(Modifier.height(12.dp))
    MoneyCard(data, openSpending)
    Spacer(Modifier.height(Gap))
}

@Composable
private fun NextUp(blocks: List<BlockRecord>, now: java.time.LocalDateTime) {
    val current = blocks.firstOrNull { Format.moment(it.start) <= now && now < Format.moment(it.end) }
    val next = blocks.firstOrNull { Format.moment(it.start) > now }
    val shown = current ?: next
    Card {
        if (shown == null) {
            SectionTitle("Next up")
            Text("Nothing on the calendar this week.", style = Type.body, color = palette.inkSoft)
            return@Card
        }
        val isNow = shown == current
        val start = Format.moment(shown.start)
        val end = Format.moment(shown.end)
        Box(
            Modifier
                .background(if (isNow) palette.danger else palette.accent, RoundedCornerShape(10.dp))
                .padding(horizontal = 8.dp, vertical = 2.dp),
        ) {
            Text(if (isNow) "Now" else "Next", style = Type.caption.copy(fontSize = 11.sp, fontWeight = FontWeight.SemiBold), color = palette.onAccent)
        }
        Spacer(Modifier.height(8.dp))
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.width(4.dp).height(26.dp).background(shown.colour(), RoundedCornerShape(2.dp)))
            Spacer(Modifier.width(10.dp))
            Text(shown.title, style = Type.title.copy(fontSize = 22.sp), color = palette.ink)
        }
        val place = if (shown.room.isEmpty()) "" else " · ${shown.room}"
        val detail = when {
            isNow -> "Until ${Format.time(end)}$place"
            start.toLocalDate() == now.toLocalDate() -> "At ${Format.time(start)}$place · ${Format.until(now, start)}"
            else -> "${Format.dayName(start.toLocalDate(), now.toLocalDate())} at ${Format.time(start)}$place"
        }
        Text(detail, style = Type.body, color = palette.inkSoft)
        if (isNow) {
            Spacer(Modifier.height(10.dp))
            val total = java.time.Duration.between(start, end).seconds.coerceAtLeast(1)
            val done = java.time.Duration.between(start, now).seconds
            ProgressBar(done.toFloat() / total, shown.colour())
            if (next != null) {
                val then = Format.moment(next.start)
                Spacer(Modifier.height(8.dp))
                Text(
                    "Then ${next.title} · ${Format.dayName(then.toLocalDate(), now.toLocalDate())} at ${Format.time(then)}",
                    style = Type.caption,
                    color = palette.inkSoft,
                )
            }
        }
    }
}

@Composable
private fun TodaysClasses(blocks: List<BlockRecord>, now: java.time.LocalDateTime) {
    val today = blocks.filter { Format.moment(it.start).toLocalDate() == now.toLocalDate() }
    Card {
        SectionTitle("Today")
        if (today.isEmpty()) {
            Text("No classes today.", style = Type.body, color = palette.inkSoft)
        }
        today.forEach { block ->
            val past = Format.moment(block.end) <= now
            Row(
                Modifier.fillMaxWidth().padding(vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                val alpha = if (past) 0.45f else 1f
                Text(Format.time(Format.moment(block.start)), style = Type.mono, color = palette.inkSoft.copy(alpha = alpha), modifier = Modifier.width(48.dp))
                Box(Modifier.width(3.dp).height(30.dp).background(block.colour().copy(alpha = alpha), RoundedCornerShape(2.dp)))
                Spacer(Modifier.width(10.dp))
                Column {
                    Text(block.title, style = Type.body, color = palette.ink.copy(alpha = alpha))
                    val place = if (block.room.isEmpty()) "" else " · ${block.room}"
                    Text(
                        "${Format.time(Format.moment(block.start))}–${Format.time(Format.moment(block.end))}$place",
                        style = Type.caption,
                        color = palette.inkSoft.copy(alpha = alpha),
                    )
                }
            }
        }
    }
}

@Composable
private fun FocusCard(data: AppData, timer: TimerSnapshot, actions: Actions, openFocus: () -> Unit) {
    val goal = data.focus.dailyGoal.coerceAtLeast(1)
    val fraction = data.todayMinutes.toFloat() / goal
    Card {
        SectionTitle("Focus")
        Row(verticalAlignment = Alignment.CenterVertically) {
            Ring(fraction, if (fraction >= 1f) palette.free else palette.accent, 76.dp, 7.dp) {
                Text("${(fraction * 100).toInt()}%", style = Type.mono, color = palette.ink)
            }
            Spacer(Modifier.width(16.dp))
            Column {
                Text("${data.todayMinutes} of $goal min", style = Type.title.copy(fontSize = 18.sp), color = palette.ink)
                val streak = when (data.streak) {
                    0 -> "No streak yet"
                    1 -> "1 day streak"
                    else -> "${data.streak} day streak"
                }
                Text(streak, style = Type.caption, color = palette.inkSoft)
                Spacer(Modifier.height(8.dp))
                Row(horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                    PillButton(if (timer.running) "Pause" else "Start focus", actions::toggleTimer, style = ButtonStyle.Accent, small = true)
                    PillButton("Open", openFocus, style = ButtonStyle.Ghost, small = true)
                }
            }
        }
    }
}

@Composable
private fun DueSoon(data: AppData, actions: Actions, openTasks: () -> Unit) {
    val today = data.now.toLocalDate()
    val tasks = data.tasks.filter { it.group == TaskGroup.OVERDUE || it.group == TaskGroup.TODAY }
    val exams = data.oneOffs.filter {
        !it.done && Format.moment(it.end) >= data.now && Format.moment(it.start) <= data.now.plusDays(14)
    }
    Card {
        SectionTitle("Due soon") {
            PillButton("All tasks", openTasks, style = ButtonStyle.Ghost, small = true)
        }
        if (tasks.isEmpty() && exams.isEmpty()) {
            Text("Nothing due soon.", style = Type.body, color = palette.inkSoft)
        }
        tasks.forEach { task ->
            Row(Modifier.fillMaxWidth().padding(vertical = 4.dp), verticalAlignment = Alignment.CenterVertically) {
                RoundCheck(task.done) { done -> task.id?.let { actions.setTaskDone(it, done) } }
                Spacer(Modifier.width(10.dp))
                Text(task.title, style = Type.body, color = palette.ink, modifier = Modifier.weight(1f))
                val due = task.due?.let { Format.day(it) }
                if (due != null) {
                    Text(
                        Format.relativeDay(due, today),
                        style = Type.caption,
                        color = if (due < today) palette.danger else palette.inkSoft,
                    )
                }
            }
        }
        exams.forEach { exam ->
            val start = Format.moment(exam.start)
            Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
                Box(Modifier.size(26.dp), contentAlignment = Alignment.Center) { Dot(ExamColour) }
                Spacer(Modifier.width(10.dp))
                Text(exam.title, style = Type.body, color = palette.ink, modifier = Modifier.weight(1f))
                Text(
                    "${Format.relativeDay(start.toLocalDate(), today)} ${Format.time(start)}",
                    style = Type.caption,
                    color = palette.inkSoft,
                )
            }
        }
    }
}

@Composable
private fun MoneyCard(data: AppData, openSpending: () -> Unit) {
    val spent = data.thisMonth.sumOf { it.spentCents }
    val budget = data.thisMonth.sumOf { it.budgetCents ?: 0 }
    Card {
        SectionTitle("This month") {
            PillButton("Spending", openSpending, style = ButtonStyle.Ghost, small = true)
        }
        Figure("Spent", Format.cents(spent))
        if (budget <= 0) {
            Text("Set budgets in Spending to see what is left.", style = Type.caption, color = palette.inkSoft)
            return@Card
        }
        Spacer(Modifier.height(10.dp))
        val over = spent > budget
        ProgressBar(spent.toFloat() / budget, if (over) palette.danger else palette.accent)
        Spacer(Modifier.height(4.dp))
        Text(
            if (over) "${Format.cents(spent - budget)} over budget" else "${Format.cents(budget - spent)} left of ${Format.cents(budget)}",
            style = Type.caption,
            color = if (over) palette.danger else palette.inkSoft,
        )
    }
}
