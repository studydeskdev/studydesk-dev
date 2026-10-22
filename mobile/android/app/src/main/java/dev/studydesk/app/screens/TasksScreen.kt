package dev.studydesk.app.screens

import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.DropdownMenuItem
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.Chip
import dev.studydesk.app.ui.DateField
import dev.studydesk.app.ui.EmptyState
import dev.studydesk.app.ui.Field
import dev.studydesk.app.ui.FormSheet
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.IconAction
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.ListCard
import dev.studydesk.app.ui.ListRow
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PickerField
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.RoundCheck
import dev.studydesk.app.ui.Segmented
import dev.studydesk.app.ui.SettingRow
import dev.studydesk.app.ui.Toggle
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import dev.studydesk.core.TaskGroup
import dev.studydesk.core.TaskRecord
import java.time.LocalDate

private val DueChoices = listOf("No date", "Today", "Tomorrow", "Pick")

private val GroupTitles = mapOf(
    TaskGroup.OVERDUE to "Overdue",
    TaskGroup.TODAY to "Today",
    TaskGroup.UPCOMING to "Upcoming",
    TaskGroup.NO_DATE to "No date",
    TaskGroup.DONE to "Done",
)

@Composable
fun TasksScreen(data: AppData, actions: Actions) {
    var filter by remember { mutableStateOf<String?>(null) }
    var showDone by remember { mutableStateOf(false) }
    var editing by remember { mutableStateOf<TaskRecord?>(null) }
    val today = data.now.toLocalDate()

    val subtitle = when (data.openTasks) {
        0 -> "Nothing to do."
        1 -> "1 open task"
        else -> "${data.openTasks} open tasks"
    }
    PageHeader("Tasks", subtitle)
    QuickAdd(data.subjects, today, actions)
    Spacer(Modifier.height(12.dp))

    val subjects = data.tasks.filter { it.group != TaskGroup.DONE && it.subject.isNotEmpty() }.map { it.subject }.distinct()
    if (subjects.isNotEmpty()) {
        Row(Modifier.horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(4.dp)) {
            Chip("All", filter == null) { filter = null }
            subjects.forEach { subject -> Chip(subject, filter == subject) { filter = subject } }
        }
        Spacer(Modifier.height(8.dp))
    }

    val shown = data.tasks.filter { filter == null || it.subject == filter }
    if (shown.isEmpty()) {
        Card { EmptyState("No tasks", "Type one above and press Done.") }
    }
    for (group in TaskGroup.entries) {
        val inGroup = shown.filter { it.group == group }
        if (inGroup.isEmpty()) continue
        if (group == TaskGroup.DONE) {
            PillButton(
                if (showDone) "Hide done" else "Show done (${inGroup.size})",
                { showDone = !showDone },
                style = ButtonStyle.Ghost,
                small = true,
            )
            if (!showDone) continue
        }
        Spacer(Modifier.height(8.dp))
        Row(verticalAlignment = Alignment.CenterVertically, modifier = Modifier.padding(bottom = 6.dp)) {
            Text(
                GroupTitles.getValue(group),
                style = Type.section,
                color = when (group) {
                    TaskGroup.OVERDUE -> palette.danger
                    TaskGroup.DONE -> palette.inkSoft
                    else -> palette.ink
                },
            )
            Text("  ${inGroup.size}", style = Type.caption, color = palette.inkSoft)
        }
        ListCard {
            inGroup.forEach { task -> TaskRow(task, today, actions) { editing = task } }
        }
        Spacer(Modifier.height(8.dp))
    }
    Spacer(Modifier.height(Gap))

    editing?.let { task -> EditTaskSheet(task, data.subjects, actions) { editing = null } }
}

@Composable
private fun QuickAdd(subjects: List<String>, today: LocalDate, actions: Actions) {
    var title by remember { mutableStateOf("") }
    var subject by remember { mutableStateOf("") }
    var due by remember { mutableStateOf(0) }
    var picked by remember { mutableStateOf(today.plusDays(2)) }
    val add = {
        if (title.isNotBlank()) {
            val dueDay = when (due) {
                1 -> today
                2 -> today.plusDays(1)
                3 -> picked
                else -> null
            }
            actions.saveTask(TaskRecord(null, title, subject, dueDay?.toString(), false, TaskGroup.NO_DATE)) {}
            title = ""
        }
    }
    Card {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            Field(
                title,
                { title = it },
                "Add a task",
                Modifier.weight(1f),
                keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { add() }),
            )
            PillButton("Add", add)
        }
        Spacer(Modifier.height(10.dp))
        Segmented(DueChoices, due, { due = it }, Modifier.fillMaxWidth())
        if (due == 3) {
            Spacer(Modifier.height(8.dp))
            DateField(picked, { picked = it }, Modifier.fillMaxWidth())
        }
        Spacer(Modifier.height(8.dp))
        SubjectPicker(subject, subjects) { subject = it }
    }
}

@Composable
private fun TaskRow(task: TaskRecord, today: LocalDate, actions: Actions, edit: () -> Unit) {
    ListRow(edit) {
        RoundCheck(task.done) { done -> task.id?.let { actions.setTaskDone(it, done) } }
        Column(Modifier.weight(1f)) {
            Text(
                task.title,
                style = Type.body.copy(textDecoration = if (task.done) TextDecoration.LineThrough else null),
                color = if (task.done) palette.inkSoft else palette.ink,
            )
            val meta = listOfNotNull(
                task.subject.takeIf { it.isNotEmpty() },
                task.due?.let { Format.relativeDay(Format.day(it), today) },
            )
            if (meta.isNotEmpty()) {
                Text(
                    meta.joinToString(" · "),
                    style = Type.caption,
                    color = if (task.group == TaskGroup.OVERDUE) palette.danger else palette.inkSoft,
                )
            }
        }
        IconAction(Icons.Trash, "Delete", { task.id?.let(actions::deleteTask) })
    }
}

/** A field that opens a list of known subjects, with "None" first. */
@Composable
private fun SubjectPicker(subject: String, subjects: List<String>, pick: (String) -> Unit) {
    var open by remember { mutableStateOf(false) }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Subject", style = Type.caption, color = palette.inkSoft, modifier = Modifier.padding(end = 10.dp))
        Column(Modifier.weight(1f)) {
            PickerField(subject.ifEmpty { "None" }, { open = true }, Modifier.fillMaxWidth())
            DropdownMenu(open, { open = false }, containerColor = palette.surface) {
                DropdownMenuItem({ Text("None", style = Type.body) }, { pick(""); open = false })
                subjects.forEach { name ->
                    DropdownMenuItem({ Text(name, style = Type.body) }, { pick(name); open = false })
                }
            }
        }
    }
}

@Composable
private fun EditTaskSheet(initial: TaskRecord, subjects: List<String>, actions: Actions, close: () -> Unit) {
    var title by remember { mutableStateOf(initial.title) }
    var subject by remember { mutableStateOf(initial.subject) }
    var hasDue by remember { mutableStateOf(initial.due != null) }
    var due by remember { mutableStateOf(initial.due?.let(Format::day) ?: LocalDate.now().plusDays(1)) }
    var error by remember { mutableStateOf<String?>(null) }
    FormSheet(
        title = "Edit task",
        saveLabel = "Save",
        error = error,
        onSave = {
            actions.saveTask(initial.copy(title = title, subject = subject, due = if (hasDue) due.toString() else null)) { failure ->
                if (failure == null) close() else error = failure
            }
        },
        onDismiss = close,
    ) {
        Field(title, { title = it }, "Task", Modifier.fillMaxWidth())
        SubjectPicker(subject, subjects) { subject = it }
        SettingRow("Due date") { Toggle(hasDue) { hasDue = it } }
        if (hasDue) DateField(due, { due = it }, Modifier.fillMaxWidth())
    }
}
