package dev.studydesk.app.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.ClassColours
import dev.studydesk.app.ui.ConfirmDialog
import dev.studydesk.app.ui.DateField
import dev.studydesk.app.ui.Dot
import dev.studydesk.app.ui.EmptyState
import dev.studydesk.app.ui.ExamColour
import dev.studydesk.app.ui.Field
import dev.studydesk.app.ui.FormSheet
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.IconAction
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.ListCard
import dev.studydesk.app.ui.ListRow
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.RoundCheck
import dev.studydesk.app.ui.SectionTitle
import dev.studydesk.app.ui.Segmented
import dev.studydesk.app.ui.SettingRow
import dev.studydesk.app.ui.TimeField
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.colourFromHex
import dev.studydesk.app.ui.palette
import dev.studydesk.core.BlockKind
import dev.studydesk.core.ClassRecord
import dev.studydesk.core.OneOffRecord
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import java.time.format.TextStyle
import java.util.Locale

private val Weekdays = DayOfWeek.entries.map { it.getDisplayName(TextStyle.FULL, Locale.getDefault()) }

/** Something waiting for the person to confirm its deletion. */
private sealed interface Pending {
    data class Class(val record: ClassRecord) : Pending
    data class Exam(val record: OneOffRecord) : Pending
}

@Composable
fun ScheduleScreen(data: AppData, actions: Actions) {
    var selectedDay by remember { mutableStateOf(data.now.toLocalDate()) }
    var editingClass by remember { mutableStateOf<ClassRecord?>(null) }
    var editingExam by remember { mutableStateOf<OneOffRecord?>(null) }
    var pending by remember { mutableStateOf<Pending?>(null) }
    var showPast by remember { mutableStateOf(false) }

    PageHeader("Schedule", "Classes repeat every week.") {
        PillButton("Class", { editingClass = blankClass(selectedDay) }, style = ButtonStyle.Secondary, small = true, icon = Icons.Plus)
        PillButton("Exam", { editingExam = blankExam(selectedDay) }, small = true, icon = Icons.Plus)
    }

    WeekStrip(data, selectedDay, actions) { selectedDay = it }
    Spacer(Modifier.height(12.dp))
    DayAgenda(data, selectedDay)
    Spacer(Modifier.height(Gap))

    SectionTitle("Classes")
    if (data.classes.isEmpty()) {
        Card { EmptyState("No classes yet", "Add the classes you go to each week.") }
    } else {
        ListCard {
            data.classes.forEach { record ->
                ListRow({ editingClass = record }) {
                    Dot(colourFromHex(record.colour), 10.dp)
                    Column(Modifier.weight(1f)) {
                        Text(record.title, style = Type.body, color = palette.ink)
                        val place = if (record.room.isEmpty()) "" else " · ${record.room}"
                        Text(
                            "${Weekdays[record.weekday.toInt()].take(3)} ${record.start}–${record.end}$place",
                            style = Type.caption,
                            color = palette.inkSoft,
                        )
                    }
                    IconAction(Icons.Trash, "Delete", { pending = Pending.Class(record) })
                }
            }
        }
    }
    Spacer(Modifier.height(Gap))

    SectionTitle("Exams and deadlines")
    val (upcoming, past) = data.oneOffs.partition { !it.done && Format.moment(it.end) >= data.now }
    if (data.oneOffs.isEmpty()) {
        Card { EmptyState("Nothing coming up", "Exams and deadlines show up here.") }
    } else {
        ListCard {
            if (upcoming.isEmpty()) {
                ListRow { Text("Nothing coming up.", style = Type.body, color = palette.inkSoft) }
            }
            upcoming.forEach { ExamRow(it, data.now, actions, { editingExam = it }, { pending = Pending.Exam(it) }) }
            if (showPast) {
                past.reversed().forEach { ExamRow(it, data.now, actions, { editingExam = it }, { pending = Pending.Exam(it) }) }
            }
        }
        if (past.isNotEmpty()) {
            PillButton(
                if (showPast) "Hide past" else "Show past (${past.size})",
                { showPast = !showPast },
                style = ButtonStyle.Ghost,
                small = true,
                modifier = Modifier.padding(top = 6.dp),
            )
        }
    }
    Spacer(Modifier.height(Gap))

    editingClass?.let { record -> ClassSheet(record, actions) { editingClass = null } }
    editingExam?.let { record -> ExamSheet(record, actions) { editingExam = null } }
    when (val item = pending) {
        is Pending.Class -> ConfirmDialog(
            "Delete ${item.record.title}?",
            "The class is removed for good.",
            "Delete",
            { item.record.id?.let(actions::deleteClass); pending = null },
            { pending = null },
        )
        is Pending.Exam -> ConfirmDialog(
            "Delete ${item.record.title}?",
            "The exam or deadline is removed for good.",
            "Delete",
            { item.record.id?.let(actions::deleteOneOff); pending = null },
            { pending = null },
        )
        null -> {}
    }
}

/** The week's seven days to pick from, with arrows to the weeks around it. */
@Composable
private fun WeekStrip(data: AppData, selected: LocalDate, actions: Actions, select: (LocalDate) -> Unit) {
    val today = data.now.toLocalDate()
    val monday = data.weekStart
    Card(padding = androidx.compose.foundation.layout.PaddingValues(12.dp)) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Text(
                monday.format(java.time.format.DateTimeFormatter.ofPattern("MMMM yyyy")),
                style = Type.section,
                color = palette.ink,
                modifier = Modifier.weight(1f).padding(start = 4.dp),
            )
            if (monday != today.with(DayOfWeek.MONDAY)) {
                PillButton("Today", {
                    actions.showWeek(today.with(DayOfWeek.MONDAY))
                    select(today)
                }, style = ButtonStyle.Ghost, small = true)
            }
            IconAction(Icons.Left, "Previous week", {
                actions.showWeek(monday.minusWeeks(1))
                select(selected.minusWeeks(1))
            })
            IconAction(Icons.Right, "Next week", {
                actions.showWeek(monday.plusWeeks(1))
                select(selected.plusWeeks(1))
            })
        }
        Spacer(Modifier.height(8.dp))
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween) {
            for (offset in 0L until 7L) {
                val day = monday.plusDays(offset)
                val chosen = day == selected
                val busy = data.week.any { Format.moment(it.start).toLocalDate() == day }
                Column(
                    Modifier
                        .weight(1f)
                        .clip(RoundedCornerShape(10.dp))
                        .clickable { select(day) }
                        .padding(vertical = 6.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(
                        day.dayOfWeek.getDisplayName(TextStyle.NARROW, Locale.getDefault()),
                        style = Type.caption,
                        color = palette.inkSoft,
                    )
                    Spacer(Modifier.height(4.dp))
                    Box(
                        Modifier
                            .size(34.dp)
                            .background(
                                when {
                                    chosen -> palette.ink
                                    day == today -> palette.accentSoft
                                    else -> androidx.compose.ui.graphics.Color.Transparent
                                },
                                CircleShape,
                            ),
                        contentAlignment = Alignment.Center,
                    ) {
                        Text(
                            day.dayOfMonth.toString(),
                            style = Type.label,
                            color = when {
                                chosen -> palette.background
                                day == today -> palette.accentDeep
                                else -> palette.ink
                            },
                        )
                    }
                    Spacer(Modifier.height(4.dp))
                    Box(Modifier.size(4.dp).background(if (busy) palette.inkSoft else androidx.compose.ui.graphics.Color.Transparent, CircleShape))
                }
            }
        }
    }
}

/** What is on the chosen day, in time order. */
@Composable
private fun DayAgenda(data: AppData, day: LocalDate) {
    val blocks = data.week.filter { Format.moment(it.start).toLocalDate() == day }
    val tasks = data.tasks.filter { !it.done && it.due == day.toString() }
    Card {
        // "Today · Thu 22 Oct" near today, the full date further out.
        val near = java.time.temporal.ChronoUnit.DAYS.between(data.now.toLocalDate(), day) in -1..1
        SectionTitle(if (near) "${Format.relativeDay(day, data.now.toLocalDate())} · ${Format.shortDay(day)}" else Format.longDay(day))
        if (blocks.isEmpty() && tasks.isEmpty()) {
            Text("Nothing on this day.", style = Type.body, color = palette.inkSoft)
        }
        blocks.forEach { block ->
            val colour = if (block.kind == BlockKind.EXAM) ExamColour else colourFromHex(block.colour)
            Row(
                Modifier
                    .fillMaxWidth()
                    .padding(vertical = 4.dp)
                    .clip(RoundedCornerShape(8.dp))
                    .background(colour.copy(alpha = if (palette.dark) 0.24f else 0.13f))
                    .padding(end = 10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Box(Modifier.width(4.dp).height(52.dp).background(colour))
                Spacer(Modifier.width(10.dp))
                Column(Modifier.weight(1f).padding(vertical = 8.dp)) {
                    Text(block.title, style = Type.label, color = palette.ink)
                    val place = if (block.room.isEmpty()) "" else " · ${block.room}"
                    Text(
                        "${Format.time(Format.moment(block.start))}–${Format.time(Format.moment(block.end))}$place",
                        style = Type.caption,
                        color = palette.inkSoft,
                    )
                }
            }
        }
        if (tasks.isNotEmpty()) {
            Spacer(Modifier.height(6.dp))
            Text(
                if (tasks.size == 1) "1 task due" else "${tasks.size} tasks due",
                style = Type.caption,
                color = palette.accentDeep,
                modifier = Modifier
                    .background(palette.accentSoft, RoundedCornerShape(8.dp))
                    .padding(horizontal = 8.dp, vertical = 3.dp),
            )
        }
    }
}

@Composable
private fun ExamRow(item: OneOffRecord, now: LocalDateTime, actions: Actions, edit: () -> Unit, delete: () -> Unit) {
    val start = Format.moment(item.start)
    ListRow(edit) {
        RoundCheck(item.done) { actions.setOneOffDone(item, it) }
        Column(Modifier.weight(1f)) {
            Text(
                item.title,
                style = Type.body.copy(textDecoration = if (item.done) androidx.compose.ui.text.style.TextDecoration.LineThrough else null),
                color = if (item.done) palette.inkSoft else palette.ink,
            )
            Text(
                "${Format.relativeDay(start.toLocalDate(), now.toLocalDate())} · ${Format.shortDay(start.toLocalDate())} ${Format.time(start)}–${Format.time(Format.moment(item.end))}",
                style = Type.caption,
                color = palette.inkSoft,
            )
        }
        IconAction(Icons.Trash, "Delete", delete)
    }
}

private fun blankClass(day: LocalDate) = ClassRecord(
    id = null,
    title = "",
    weekday = (day.dayOfWeek.value - 1).toUByte(),
    start = "09:00",
    end = "10:00",
    room = "",
    colour = ClassColours[0],
)

private fun blankExam(day: LocalDate) = OneOffRecord(
    id = null,
    title = "",
    start = "${day}T09:00",
    end = "${day}T10:00",
    done = false,
)

@Composable
private fun ClassSheet(initial: ClassRecord, actions: Actions, close: () -> Unit) {
    var record by remember { mutableStateOf(initial) }
    var error by remember { mutableStateOf<String?>(null) }
    var dayIndex by remember { mutableStateOf(initial.weekday.toInt()) }
    FormSheet(
        title = if (initial.id == null) "New class" else "Edit class",
        saveLabel = "Save class",
        error = error,
        onSave = {
            actions.saveClass(record.copy(weekday = dayIndex.toUByte())) { failure ->
                if (failure == null) close() else error = failure
            }
        },
        onDismiss = close,
    ) {
        Field(record.title, { record = record.copy(title = it) }, "Algebra II", Modifier.fillMaxWidth())
        Segmented(Weekdays.map { it.take(1) }, dayIndex, { dayIndex = it }, Modifier.fillMaxWidth())
        SettingRow("Time") {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                TimeField(Format.timeOfDay(record.start), { record = record.copy(start = Format.time(it)) })
                Text("to", style = Type.caption, color = palette.inkSoft)
                TimeField(Format.timeOfDay(record.end), { record = record.copy(end = Format.time(it)) })
            }
        }
        Field(record.room, { record = record.copy(room = it) }, "Room (optional)", Modifier.fillMaxWidth())
        Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
            ClassColours.forEach { hex ->
                val chosen = hex.equals(record.colour, ignoreCase = true)
                Box(
                    Modifier
                        .size(30.dp)
                        .clip(CircleShape)
                        .border(if (chosen) 2.dp else 0.dp, if (chosen) palette.ink else androidx.compose.ui.graphics.Color.Transparent, CircleShape)
                        .padding(4.dp)
                        .background(colourFromHex(hex), CircleShape)
                        .clickable { record = record.copy(colour = hex) },
                )
            }
        }
    }
}

@Composable
private fun ExamSheet(initial: OneOffRecord, actions: Actions, close: () -> Unit) {
    var title by remember { mutableStateOf(initial.title) }
    var start by remember { mutableStateOf(Format.moment(initial.start)) }
    var end by remember { mutableStateOf(Format.moment(initial.end)) }
    var error by remember { mutableStateOf<String?>(null) }
    FormSheet(
        title = if (initial.id == null) "New exam or deadline" else "Edit exam or deadline",
        saveLabel = if (initial.id == null) "Add" else "Save",
        error = error,
        onSave = {
            val record = initial.copy(title = title, start = dev.studydesk.app.Core.moment(start), end = dev.studydesk.app.Core.moment(end))
            actions.saveOneOff(record) { failure -> if (failure == null) close() else error = failure }
        },
        onDismiss = close,
    ) {
        Field(title, { title = it }, "Chemistry exam", Modifier.fillMaxWidth())
        Text("Starts", style = Type.caption, color = palette.inkSoft)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            DateField(start.toLocalDate(), { day ->
                val length = java.time.Duration.between(start, end)
                start = day.atTime(start.toLocalTime())
                // The end moves along, keeping the length.
                end = start.plus(length)
            }, Modifier.weight(1f))
            TimeField(start.toLocalTime(), { time: LocalTime ->
                val length = java.time.Duration.between(start, end)
                start = start.toLocalDate().atTime(time)
                end = start.plus(length)
            })
        }
        Text("Ends", style = Type.caption, color = palette.inkSoft)
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            DateField(end.toLocalDate(), { end = it.atTime(end.toLocalTime()) }, Modifier.weight(1f))
            TimeField(end.toLocalTime(), { end = end.toLocalDate().atTime(it) })
        }
    }
}
