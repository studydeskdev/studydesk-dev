package dev.studydesk.app.screens

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.unit.dp
import dev.studydesk.app.Actions
import dev.studydesk.app.AppData
import dev.studydesk.app.ui.ButtonStyle
import dev.studydesk.app.ui.Card
import dev.studydesk.app.ui.ConfirmDialog
import dev.studydesk.app.ui.Format
import dev.studydesk.app.ui.Gap
import dev.studydesk.app.ui.Hairline
import dev.studydesk.app.ui.IconAction
import dev.studydesk.app.ui.Icons
import dev.studydesk.app.ui.ListCard
import dev.studydesk.app.ui.ListRow
import dev.studydesk.app.ui.PageHeader
import dev.studydesk.app.ui.PillButton
import dev.studydesk.app.ui.SectionTitle
import dev.studydesk.app.ui.Segmented
import dev.studydesk.app.ui.SettingRow
import dev.studydesk.app.ui.ThemeChoice
import dev.studydesk.app.ui.Toggle
import dev.studydesk.app.ui.Type
import dev.studydesk.app.ui.palette
import dev.studydesk.core.BackupRecord

/** What Settings asks the activity for: the system's file pickers. */
class FilePickers(
    val exportData: () -> Unit,
    val importData: () -> Unit,
    val exportCalendar: () -> Unit,
)

/** How many backups the list shows. */
private const val BACKUPS_SHOWN = 6

@Composable
fun SettingsScreen(data: AppData, actions: Actions, files: FilePickers, version: String) {
    var restoring by remember { mutableStateOf<BackupRecord?>(null) }
    var importing by remember { mutableStateOf(false) }
    PageHeader("Settings")

    SectionTitle("Appearance")
    Card {
        Segmented(
            ThemeChoice.entries.map { it.label },
            data.theme.ordinal,
            { actions.setTheme(ThemeChoice.entries[it]) },
            Modifier.fillMaxWidth(),
        )
    }
    Spacer(Modifier.height(Gap))

    SectionTitle("Notifications")
    Card {
        val prefs = data.reminders
        SettingRow("Before each class", if (prefs.classMinutes == 0L) "Off" else "${prefs.classMinutes} min before") {
            Row(verticalAlignment = Alignment.CenterVertically) {
                IconAction(Icons.Left, "Less", {
                    actions.setReminders(prefs.copy(classMinutes = (prefs.classMinutes - 5).coerceAtLeast(0)))
                })
                IconAction(Icons.Right, "More", {
                    actions.setReminders(prefs.copy(classMinutes = (prefs.classMinutes + 5).coerceAtMost(60)))
                })
            }
        }
        SettingRow("Exams and deadlines", "A day and an hour before") {
            Toggle(prefs.exams) { actions.setReminders(prefs.copy(exams = it)) }
        }
        SettingRow("Tasks due today", "At 9:00") {
            Toggle(prefs.tasks) { actions.setReminders(prefs.copy(tasks = it)) }
        }
    }
    Spacer(Modifier.height(Gap))

    SectionTitle("Your data")
    Card {
        Text(
            "Everything stays on this phone. A backup is made each day and the last seven are kept.",
            style = Type.caption,
            color = palette.inkSoft,
        )
        Spacer(Modifier.height(12.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            PillButton("Back up now", actions::backUpNow, style = ButtonStyle.Secondary, small = true)
            PillButton("Export .ics", files.exportCalendar, style = ButtonStyle.Secondary, small = true)
        }
        if (data.backups.isNotEmpty()) {
            Spacer(Modifier.height(8.dp))
            data.backups.take(BACKUPS_SHOWN).forEach { backup ->
                Row(Modifier.fillMaxWidth().height(44.dp), verticalAlignment = Alignment.CenterVertically) {
                    val made = runCatching { Format.moment(backup.made) }.getOrNull()
                    Text(
                        if (backup.daily) {
                            "Daily · ${made?.let { Format.shortDay(it.toLocalDate()) }.orEmpty()}"
                        } else {
                            "By hand · ${made?.let { "${Format.shortDay(it.toLocalDate())}, ${Format.time(it)}" }.orEmpty()}"
                        },
                        style = Type.body,
                        color = palette.ink,
                        modifier = Modifier.weight(1f),
                    )
                    PillButton("Restore", { restoring = backup }, style = ButtonStyle.Ghost, small = true)
                }
            }
        }
        Spacer(Modifier.height(12.dp))
        Hairline()
        Spacer(Modifier.height(12.dp))
        Text("Move to or from the computer", style = Type.label, color = palette.ink)
        Text(
            "Export makes a file to import on the desktop in Settings. Import replaces what is here with a file from it.",
            style = Type.caption,
            color = palette.inkSoft,
        )
        Spacer(Modifier.height(10.dp))
        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            PillButton("Export data", files.exportData, small = true)
            PillButton("Import data", { importing = true }, style = ButtonStyle.Secondary, small = true)
        }
    }
    Spacer(Modifier.height(Gap))
    Text("Studydesk $version", style = Type.caption, color = palette.inkSoft)
    Spacer(Modifier.height(Gap))

    restoring?.let { backup ->
        ConfirmDialog(
            "Restore this backup?",
            "Everything is replaced with the backup. What is here now is backed up first.",
            "Restore",
            { actions.restore(backup); restoring = null },
            { restoring = null },
        )
    }
    if (importing) {
        ConfirmDialog(
            "Import data?",
            "Everything here is replaced with the file you pick. What is here now is backed up first.",
            "Choose file",
            { importing = false; files.importData() },
            { importing = false },
        )
    }
}

/** Spending, Notes and Settings, behind More in the bottom bar. */
@Composable
fun MoreScreen(openSpending: () -> Unit, openNotes: () -> Unit, openSettings: () -> Unit) {
    PageHeader("More")
    ListCard {
        MoreRow(Icons.Wallet, "Spending", "Expenses and budgets", openSpending)
        MoreRow(Icons.Note, "Notes", "Searchable Markdown notes", openNotes)
        MoreRow(Icons.Settings, "Settings", "Theme, notifications and your data", openSettings)
    }
}

@Composable
private fun MoreRow(icon: ImageVector, title: String, detail: String, open: () -> Unit) {
    ListRow(open) {
        Icon(icon, contentDescription = null, tint = palette.ink, modifier = Modifier.size(22.dp))
        Column(Modifier.weight(1f)) {
            Text(title, style = Type.body, color = palette.ink)
            Text(detail, style = Type.caption, color = palette.inkSoft)
        }
        Icon(Icons.Right, contentDescription = null, tint = palette.inkSoft, modifier = Modifier.size(18.dp))
    }
}
