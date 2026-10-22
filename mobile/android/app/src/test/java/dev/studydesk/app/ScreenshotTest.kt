package dev.studydesk.app

import android.net.Uri
import androidx.compose.runtime.Composable
import com.github.takahirom.roborazzi.captureRoboImage
import dev.studydesk.app.focus.FocusSettings
import dev.studydesk.app.focus.Phase
import dev.studydesk.app.focus.TimerSnapshot
import dev.studydesk.app.screens.FilePickers
import dev.studydesk.app.ui.StudydeskTheme
import dev.studydesk.app.ui.ThemeChoice
import dev.studydesk.core.BackupRecord
import dev.studydesk.core.BlockKind
import dev.studydesk.core.BlockRecord
import dev.studydesk.core.CategoryRecord
import dev.studydesk.core.ClassRecord
import dev.studydesk.core.DayMinutes
import dev.studydesk.core.EntryRecord
import dev.studydesk.core.NoteRecord
import dev.studydesk.core.OneOffRecord
import dev.studydesk.core.ReminderPreferences
import dev.studydesk.core.SubjectMinutes
import dev.studydesk.core.TaskGroup
import dev.studydesk.core.TaskRecord
import dev.studydesk.core.TotalRecord
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.YearMonth
import java.time.temporal.TemporalAdjusters
import kotlin.random.Random

/**
 * Pictures of every screen with sample data, in light and dark, for looking
 * at the design without a phone. Written to `app/build/outputs/roborazzi`.
 */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(sdk = [35], qualifiers = "w411dp-h891dp-xxhdpi")
class ScreenshotTest {
    // Thursday 22 October 2026, mid-afternoon, as in the desktop's pictures.
    private val now = LocalDateTime.of(2026, 10, 22, 14, 10)
    private val today = now.toLocalDate()
    private val monday = today.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY))

    private val classes = listOf(
        ClassRecord(1, "Linear Algebra", 0u, "09:00", "10:30", "B2.14", "#0A84FF"),
        ClassRecord(2, "Data Structures", 0u, "11:00", "12:30", "Lab 3", "#30B158"),
        ClassRecord(3, "Physics II", 1u, "08:30", "10:00", "A1", "#FF9F0A"),
        ClassRecord(4, "Statistics", 1u, "09:30", "11:00", "C4", "#BF5AF2"),
        ClassRecord(5, "Operating Systems", 3u, "13:00", "15:00", "Lab 1", "#FF375F"),
        ClassRecord(6, "Seminar: Ethics", 3u, "16:00", "17:00", "Aula", "#40C8E0"),
        ClassRecord(7, "Data Structures", 4u, "10:00", "11:30", "Lab 3", "#30B158"),
    )

    private val oneOffs = listOf(
        OneOffRecord(1, "Algebra homework 3", "${today.minusDays(3)}T18:00", "${today.minusDays(3)}T19:00", true),
        OneOffRecord(2, "Physics II midterm", "${today.plusDays(2)}T14:00", "${today.plusDays(2)}T16:00", false),
        OneOffRecord(3, "OS project deadline", "${today.plusDays(6)}T23:00", "${today.plusDays(6)}T23:59", false),
    )

    private fun blocks(first: LocalDate, days: Long): List<BlockRecord> =
        (0 until days).flatMap { offset ->
            val day = first.plusDays(offset)
            classes.filter { it.weekday.toInt() == day.dayOfWeek.value - 1 }.map {
                BlockRecord(BlockKind.CLASS, it.id, it.title, it.room, it.colour, "${day}T${it.start}", "${day}T${it.end}")
            } + oneOffs.filter { !it.done && it.start.startsWith(day.toString()) }.map {
                BlockRecord(BlockKind.EXAM, it.id, it.title, "", "", it.start, it.end)
            }
        }.sortedBy { it.start }

    private val tasks = listOf(
        TaskRecord(3, "Revise sorting algorithms", "Data Structures", today.minusDays(1).toString(), false, TaskGroup.OVERDUE),
        TaskRecord(1, "Read chapter 5", "Physics II", today.toString(), false, TaskGroup.TODAY),
        TaskRecord(2, "Problem set 4", "Linear Algebra", today.plusDays(1).toString(), false, TaskGroup.UPCOMING),
        TaskRecord(5, "Print the OS project report", "Operating Systems", today.plusDays(5).toString(), false, TaskGroup.UPCOMING),
        TaskRecord(4, "Email the TA about the lab", "", null, false, TaskGroup.NO_DATE),
        TaskRecord(6, "Buy a calculator", "", today.minusDays(2).toString(), true, TaskGroup.DONE),
    )

    private val categories = listOf(
        CategoryRecord(1, "Books", 8000),
        CategoryRecord(2, "Food", 25000),
        CategoryRecord(3, "Fun", null),
        CategoryRecord(4, "Transport", 6000),
    )

    private val days = Random(7).let { random ->
        (0L until 180L).mapNotNull { back ->
            if (random.nextFloat() < 0.35f && back > 2) null else DayMinutes(today.minusDays(back).toString(), (25 * (1 + random.nextInt(5))).toUInt())
        }.sortedBy { it.day }
    }

    private val data = AppData(
        now = now,
        classes = classes,
        oneOffs = oneOffs,
        upcoming = blocks(today, 8),
        weekStart = monday,
        week = blocks(monday, 7),
        tasks = tasks,
        notes = listOf(
            NoteRecord(1, "Exam plan", "# Physics midterm\n\n- [ ] Chapter 4 problems\n- [ ] Past paper 2023\n- [x] Formula sheet\n\nAsk about **error propagation**.", "${today}T12:00"),
            NoteRecord(2, "Data Structures notes", "Red-black trees keep height `O(log n)`.\n\n1. Insert like a BST\n2. Recolour\n3. Rotate", "${today.minusDays(1)}T18:00"),
            NoteRecord(3, "Books to borrow", "Tanenbaum, *Modern Operating Systems*\nStrang, *Linear Algebra*", "${today.minusDays(4)}T09:00"),
        ),
        month = YearMonth.from(today),
        categories = categories,
        entries = listOf(
            EntryRecord(1, 1705, 3, "Bus pass", today.toString()),
            EntryRecord(2, 2900, 1, "Train", today.minusDays(1).toString()),
            EntryRecord(3, 440, 4, "Bus pass", today.minusDays(1).toString()),
            EntryRecord(4, 492, 3, "Lunch", today.minusDays(2).toString()),
            EntryRecord(5, 1747, 2, "Groceries", today.minusDays(2).toString()),
            EntryRecord(6, 925, 3, "Textbook", today.minusDays(3).toString()),
        ),
        totals = listOf(
            TotalRecord("Books", 12139, 8000),
            TotalRecord("Food", 12904, 25000),
            TotalRecord("Fun", 20476, null),
            TotalRecord("Transport", 6768, 6000),
        ),
        thisMonth = listOf(
            TotalRecord("Books", 12139, 8000),
            TotalRecord("Food", 12904, 25000),
            TotalRecord("Fun", 20476, null),
            TotalRecord("Transport", 6768, 6000),
        ),
        todayMinutes = 100,
        weekBySubject = listOf(
            SubjectMinutes("Statistics", 100u),
            SubjectMinutes("Physics II", 75u),
            SubjectMinutes("Operating Systems", 75u),
            SubjectMinutes("Linear Algebra", 50u),
        ),
        days = days,
        streak = 4,
        subjects = listOf("Statistics", "Physics II", "Operating Systems", "Linear Algebra", "Data Structures"),
        subject = "",
        focus = FocusSettings(),
        reminders = ReminderPreferences(5, true, true),
        theme = ThemeChoice.Light,
        backups = listOf(
            BackupRecord("/data/backups/daily-2026-10-22.sqlite", "2026-10-22T00:00", true),
            BackupRecord("/data/backups/manual-2026-10-20-191500.sqlite", "2026-10-20T19:15", false),
            BackupRecord("/data/backups/daily-2026-10-21.sqlite", "2026-10-21T00:00", true),
        ),
    )

    private val running = TimerSnapshot(
        phase = Phase.Work,
        running = false,
        remainingMs = 18 * 60_000L + 42_000L,
        totalMs = 25 * 60_000L,
    )

    private fun shoot(name: String, theme: ThemeChoice = ThemeChoice.Light, content: @Composable () -> Unit) {
        captureRoboImage("build/outputs/roborazzi/$name.png") {
            StudydeskTheme(theme, content)
        }
    }

    @Composable
    private fun app(tab: Tab, page: Page? = null) {
        StudydeskApp(
            data = data,
            timer = running,
            actions = NoActions,
            files = FilePickers({}, {}, {}),
            exportCsv = {},
            version = "0.3.0",
            message = null,
            messageShown = {},
            startTab = tab,
            startPage = page,
        )
    }

    @Test fun today() = shoot("today") { app(Tab.Today) }
    @Test fun todayDark() = shoot("today-dark", ThemeChoice.Dark) { app(Tab.Today) }
    @Test fun schedule() = shoot("schedule") { app(Tab.Schedule) }
    @Test fun scheduleDark() = shoot("schedule-dark", ThemeChoice.Dark) { app(Tab.Schedule) }
    @Test fun tasks() = shoot("tasks") { app(Tab.Tasks) }
    @Test fun focus() = shoot("focus") { app(Tab.Focus) }
    @Test fun focusDark() = shoot("focus-dark", ThemeChoice.Dark) { app(Tab.Focus) }
    @Test fun more() = shoot("more") { app(Tab.More) }
    @Test fun spending() = shoot("spending") { app(Tab.More, Page.Spending) }
    @Test fun notes() = shoot("notes") { app(Tab.More, Page.Notes) }
    @Test fun note() = shoot("note") { app(Tab.More, Page.Note(data.notes[0])) }
    @Test fun settings() = shoot("settings") { app(Tab.More, Page.Settings) }
    @Test fun settingsDark() = shoot("settings-dark", ThemeChoice.Dark) { app(Tab.More, Page.Settings) }
}

/** Actions that do nothing, for pictures. */
private object NoActions : Actions {
    override fun saveClass(record: ClassRecord, done: (String?) -> Unit) {}
    override fun deleteClass(id: Long) {}
    override fun saveOneOff(record: OneOffRecord, done: (String?) -> Unit) {}
    override fun setOneOffDone(record: OneOffRecord, done: Boolean) {}
    override fun deleteOneOff(id: Long) {}
    override fun showWeek(monday: LocalDate) {}
    override fun saveTask(record: TaskRecord, done: (String?) -> Unit) {}
    override fun setTaskDone(id: Long, done: Boolean) {}
    override fun deleteTask(id: Long) {}
    override fun saveNote(record: NoteRecord, saved: (Long) -> Unit) {}
    override fun deleteNote(id: Long) {}
    override fun showMonth(month: YearMonth) {}
    override fun saveEntry(record: EntryRecord, done: (String?) -> Unit) {}
    override fun deleteEntry(id: Long) {}
    override fun addCategory(name: String) {}
    override fun setBudget(categoryId: Long, cents: Long?) {}
    override fun countEntries(categoryId: Long, counted: (Long) -> Unit) {}
    override fun deleteCategory(categoryId: Long) {}
    override fun setSubject(subject: String) {}
    override fun toggleTimer() {}
    override fun resetTimer() {}
    override fun skipPhase() {}
    override fun saveFocus(settings: FocusSettings) {}
    override fun setTheme(choice: ThemeChoice) {}
    override fun setReminders(preferences: ReminderPreferences) {}
    override fun backUpNow() {}
    override fun restore(backup: BackupRecord) {}
    override fun exportData(uri: Uri) {}
    override fun importData(uri: Uri) {}
    override fun exportCalendar(uri: Uri) {}
    override fun exportCsv(uri: Uri) {}
}
