package dev.studydesk.app.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.withStyle
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.ConfirmDialog
import dev.studydesk.app.ui.EmptyState
import dev.studydesk.app.ui.Field
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.GeistMono
import dev.studydesk.app.ui.Hairline
import dev.studydesk.app.ui.IconAction
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.ListCard
import dev.studydesk.app.ui.ListRow
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.Segmented
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import dev.studydesk.core.NoteRecord
import kotlinx.coroutines.delay

/** How long after the last keystroke a note is saved. */
private const val AUTOSAVE_MS = 800L

@Composable
fun NotesScreen(data: AppData, open: (NoteRecord) -> Unit) {
    var search by remember { mutableStateOf("") }
    PageHeader("Notes") {
        PillButton("New", { open(NoteRecord(null, "", "", "")) }, small = true, icon = Icons.Plus)
    }
    Field(search, { search = it }, "Search", Modifier.fillMaxWidth())
    Spacer(Modifier.height(12.dp))
    val needle = search.trim().lowercase()
    val shown = data.notes.filter {
        needle.isEmpty() || it.title.lowercase().contains(needle) || it.body.lowercase().contains(needle)
    }
    if (shown.isEmpty()) {
        Card {
            if (needle.isEmpty()) EmptyState("No notes yet", "Start one with New.") else EmptyState("Nothing matches", "Try another word.")
        }
    } else {
        ListCard {
            shown.forEach { note ->
                ListRow({ open(note) }) {
                    Column(Modifier.weight(1f)) {
                        Text(note.title.ifBlank { "Untitled" }, style = Type.label, color = palette.ink, maxLines = 1)
                        Text(
                            note.body.lineSequence().map { it.trim() }.firstOrNull { it.isNotEmpty() } ?: "No text yet",
                            style = Type.caption,
                            color = palette.inkSoft,
                            maxLines = 1,
                        )
                    }
                    Text(
                        runCatching { Format.shortDay(Format.moment(note.updatedAt).toLocalDate()) }.getOrDefault(""),
                        style = Type.caption,
                        color = palette.inkSoft,
                    )
                }
            }
        }
    }
    Spacer(Modifier.height(Gap))
}

/** One note, saved as you type and when you leave. */
@Composable
fun NoteEditor(initial: NoteRecord, actions: Actions, close: () -> Unit) {
    var id by remember { mutableStateOf(initial.id) }
    var title by remember { mutableStateOf(initial.title) }
    var body by remember { mutableStateOf(initial.body) }
    var dirty by remember { mutableStateOf(initial.id == null) }
    var mode by remember { mutableStateOf(0) }
    var confirm by remember { mutableStateOf(false) }

    val save = {
        if (dirty) {
            dirty = false
            actions.saveNote(NoteRecord(id, title, body, "")) { saved -> id = saved }
        }
    }
    LaunchedEffect(title, body) {
        if (dirty) {
            delay(AUTOSAVE_MS)
            save()
        }
    }
    val latestSave by rememberUpdatedState(save)
    DisposableEffect(Unit) { onDispose { latestSave() } }

    Row(Modifier.fillMaxWidth().padding(vertical = 8.dp), verticalAlignment = Alignment.CenterVertically) {
        IconAction(Icons.Back, "Back", { save(); close() }, tint = palette.ink)
        Spacer(Modifier.weight(1f))
        Segmented(listOf("Write", "Preview"), mode, { mode = it }, Modifier.width(180.dp))
        IconAction(Icons.Trash, "Delete note", { confirm = true })
    }
    BasicTextField(
        value = title,
        onValueChange = { title = it; dirty = true },
        textStyle = Type.pageTitle.copy(fontSize = 24.sp, color = palette.ink),
        cursorBrush = SolidColor(palette.accent),
        modifier = Modifier.fillMaxWidth().padding(vertical = 8.dp),
        decorationBox = { inner ->
            if (title.isEmpty()) Text("Title", style = Type.pageTitle.copy(fontSize = 24.sp), color = palette.inkSoft)
            inner()
        },
    )
    Hairline()
    Spacer(Modifier.height(12.dp))
    if (mode == 0) {
        BasicTextField(
            value = body,
            onValueChange = { body = it; dirty = true },
            textStyle = Type.body.copy(fontSize = 16.sp, lineHeight = 24.sp, color = palette.ink),
            cursorBrush = SolidColor(palette.accent),
            modifier = Modifier.fillMaxWidth().height(480.dp),
            decorationBox = { inner ->
                if (body.isEmpty()) Text("Start writing…", style = Type.body.copy(fontSize = 16.sp), color = palette.inkSoft)
                inner()
            },
        )
    } else {
        Markdown(body)
    }
    Spacer(Modifier.height(Gap))

    if (confirm) {
        ConfirmDialog(
            "Delete ${title.ifBlank { "Untitled" }}?",
            "The note is removed for good.",
            "Delete",
            {
                confirm = false
                dirty = false
                id?.let(actions::deleteNote)
                close()
            },
            { confirm = false },
        )
    }
}

/**
 * Enough Markdown for notes: headings, bullet and numbered lists, tick
 * boxes, quotes, bold, italic and code.
 */
@Composable
fun Markdown(text: String) {
    if (text.isBlank()) {
        Text("Nothing to preview.", style = Type.body, color = palette.inkSoft)
        return
    }
    Column {
        text.lines().forEach { raw ->
            val line = raw.trimEnd()
            when {
                line.startsWith("### ") -> Text(styled(line.drop(4)), style = Type.section, color = palette.ink, modifier = Modifier.padding(top = 8.dp, bottom = 2.dp))
                line.startsWith("## ") -> Text(styled(line.drop(3)), style = Type.title.copy(fontSize = 18.sp), color = palette.ink, modifier = Modifier.padding(top = 10.dp, bottom = 2.dp))
                line.startsWith("# ") -> Text(styled(line.drop(2)), style = Type.title, color = palette.ink, modifier = Modifier.padding(top = 12.dp, bottom = 4.dp))
                Regex("^\\s*[-*] \\[[ xX]] ").containsMatchIn(line) -> {
                    val done = line.contains("[x]", ignoreCase = true)
                    ListLine(if (done) "☑" else "☐", line.substringAfter("] "), done)
                }
                Regex("^\\s*[-*] ").containsMatchIn(line) -> ListLine("•", line.trimStart().drop(2))
                Regex("^\\s*\\d+[.)] ").containsMatchIn(line) -> {
                    val marker = line.trimStart().substringBefore(' ')
                    ListLine(marker, line.trimStart().substringAfter(' '))
                }
                line.startsWith("> ") -> Row(Modifier.padding(vertical = 4.dp)) {
                    Spacer(Modifier.width(3.dp).height(20.dp).background(palette.outline))
                    Text(styled(line.drop(2)), style = Type.body, color = palette.inkSoft, modifier = Modifier.padding(start = 10.dp))
                }
                line.isBlank() -> Spacer(Modifier.height(8.dp))
                else -> Text(styled(line), style = Type.body.copy(lineHeight = 24.sp), color = palette.ink)
            }
        }
    }
}

@Composable
private fun ListLine(marker: String, text: String, done: Boolean = false) {
    Row(Modifier.padding(vertical = 2.dp)) {
        Text(marker, style = Type.body, color = palette.inkSoft, modifier = Modifier.width(24.dp))
        Text(styled(text), style = Type.body, color = if (done) palette.inkSoft else palette.ink)
    }
}

/** **bold**, *italic* and `code` inside a line. */
@Composable
private fun styled(text: String): AnnotatedString {
    val codeBackground = palette.wash
    return buildAnnotatedString {
        var index = 0
        while (index < text.length) {
            when {
                text.startsWith("**", index) && text.indexOf("**", index + 2) > index -> {
                    val end = text.indexOf("**", index + 2)
                    withStyle(SpanStyle(fontWeight = FontWeight.SemiBold)) { append(text.substring(index + 2, end)) }
                    index = end + 2
                }
                text[index] == '`' && text.indexOf('`', index + 1) > index -> {
                    val end = text.indexOf('`', index + 1)
                    withStyle(SpanStyle(fontFamily = GeistMono, background = codeBackground)) { append(text.substring(index + 1, end)) }
                    index = end + 1
                }
                (text[index] == '*' || text[index] == '_') && text.indexOf(text[index], index + 1) > index + 1 -> {
                    val end = text.indexOf(text[index], index + 1)
                    withStyle(SpanStyle(fontStyle = FontStyle.Italic)) { append(text.substring(index + 1, end)) }
                    index = end + 1
                }
                else -> {
                    append(text[index])
                    index += 1
                }
            }
        }
    }
}
