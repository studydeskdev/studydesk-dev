package dev.studydesk.app

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import dev.studydesk.app.focus.FocusSettings
import dev.studydesk.app.focus.FocusTimer
import dev.studydesk.app.reminders.Reminders
import dev.studydesk.app.ui.ThemeChoice
import dev.studydesk.core.BackupRecord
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
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.io.File
import java.time.DayOfWeek
import java.time.LocalDate
import java.time.LocalDateTime
import java.time.YearMonth
import java.time.temporal.TemporalAdjusters

/** Everything the screens show, read from the core in one go. */
data class AppData(
    val now: LocalDateTime = LocalDateTime.now(),
    val classes: List<ClassRecord> = emptyList(),
    val oneOffs: List<OneOffRecord> = emptyList(),
    /** Today and the week after it, for Today. */
    val upcoming: List<BlockRecord> = emptyList(),
    /** The Monday of the week Schedule shows. */
    val weekStart: LocalDate = LocalDate.now().with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY)),
    val week: List<BlockRecord> = emptyList(),
    val tasks: List<TaskRecord> = emptyList(),
    val notes: List<NoteRecord> = emptyList(),
    val month: YearMonth = YearMonth.now(),
    val categories: List<CategoryRecord> = emptyList(),
    val entries: List<EntryRecord> = emptyList(),
    val totals: List<TotalRecord> = emptyList(),
    /** This month's totals, whatever month Spending shows. */
    val thisMonth: List<TotalRecord> = emptyList(),
    val todayMinutes: Int = 0,
    val weekBySubject: List<SubjectMinutes> = emptyList(),
    /** Focus minutes per day for the heatmap. */
    val days: List<DayMinutes> = emptyList(),
    val streak: Int = 0,
    val subjects: List<String> = emptyList(),
    val subject: String = "",
    val focus: FocusSettings = FocusSettings(),
    val reminders: ReminderPreferences = ReminderPreferences(5, true, true),
    val theme: ThemeChoice = ThemeChoice.System,
    val backups: List<BackupRecord> = emptyList(),
) {
    val weekMinutes: Int get() = weekBySubject.sumOf { it.minutes.toInt() }
    val openTasks: Int get() = tasks.count { it.group != TaskGroup.DONE }
}

/** Weeks of focus history the heatmap shows. */
const val HEATMAP_WEEKS = 26L

fun heatmapStart(today: LocalDate): LocalDate =
    today.with(TemporalAdjusters.previousOrSame(DayOfWeek.MONDAY)).minusWeeks(HEATMAP_WEEKS - 1)

/** What the screens can ask for. Tests pass a stand-in that does nothing. */
interface Actions {
    fun saveClass(record: ClassRecord, done: (String?) -> Unit)
    fun deleteClass(id: Long)
    fun saveOneOff(record: OneOffRecord, done: (String?) -> Unit)
    fun setOneOffDone(record: OneOffRecord, done: Boolean)
    fun deleteOneOff(id: Long)
    fun showWeek(monday: LocalDate)

    fun saveTask(record: TaskRecord, done: (String?) -> Unit)
    fun setTaskDone(id: Long, done: Boolean)
    fun deleteTask(id: Long)

    fun saveNote(record: NoteRecord, saved: (Long) -> Unit)
    fun deleteNote(id: Long)

    fun showMonth(month: YearMonth)
    fun saveEntry(record: EntryRecord, done: (String?) -> Unit)
    fun deleteEntry(id: Long)
    fun addCategory(name: String)
    fun setBudget(categoryId: Long, cents: Long?)
    fun countEntries(categoryId: Long, counted: (Long) -> Unit)
    fun deleteCategory(categoryId: Long)

    fun setSubject(subject: String)
    fun toggleTimer()
    fun resetTimer()
    fun skipPhase()
    fun saveFocus(settings: FocusSettings)

    fun setTheme(choice: ThemeChoice)
    fun setReminders(preferences: ReminderPreferences)
    fun backUpNow()
    fun restore(backup: BackupRecord)
    fun exportData(uri: Uri)
    fun importData(uri: Uri)
    fun exportCalendar(uri: Uri)
    fun exportCsv(uri: Uri)
}

class AppViewModel(application: Application) : AndroidViewModel(application), Actions {
    private val app: Application get() = getApplication()
    private val core by lazy { Core.get(app) }

    private val state = MutableStateFlow(AppData())
    val data: StateFlow<AppData> = state

    /** A short message for the snackbar, such as where a file went. */
    private val messageState = MutableStateFlow<String?>(null)
    val message: StateFlow<String?> = messageState

    init {
        reload()
    }

    fun messageShown() {
        messageState.value = null
    }

    /** Reads everything again. The data is small, so this stays quick. */
    fun reload() {
        viewModelScope.launch {
            val current = state.value
            val loaded = withContext(Dispatchers.IO) { load(current.weekStart, current.month) }
            state.value = loaded
        }
    }

    private fun load(weekStart: LocalDate, month: YearMonth): AppData {
        FocusTimer.load(app)
        val now = LocalDateTime.now()
        val today = now.toLocalDate()
        val focus = FocusTimer.settings(app)
        val days = core.minutesPerDay(heatmapStart(today).toString())
        return AppData(
            now = now,
            classes = core.classes(),
            oneOffs = core.oneOffs(),
            upcoming = core.blocks(today.toString(), 8u),
            weekStart = weekStart,
            week = core.blocks(weekStart.toString(), 7u),
            tasks = core.tasks(),
            notes = core.notes(),
            month = month,
            categories = core.categories(),
            entries = core.entries(month.year, month.monthValue.toUInt()),
            totals = core.totals(month.year, month.monthValue.toUInt()),
            thisMonth = YearMonth.now().let { core.totals(it.year, it.monthValue.toUInt()) },
            todayMinutes = core.minutesBySubject(today.toString()).sumOf { it.minutes.toInt() },
            weekBySubject = core.minutesBySubject(today.minusDays(6).toString()),
            days = days,
            streak = core.streak(focus.dailyGoal.toUInt()).toInt(),
            subjects = core.subjects(),
            subject = Settings.string(core, "focus.subject").orEmpty(),
            focus = focus,
            reminders = Reminders.preferences(app),
            theme = ThemeChoice.fromId(Settings.string(core, "mobile.theme")),
            backups = core.backups(),
        )
    }

    /** Runs a change in the background, then reloads; errors reach [done]. */
    private fun change(
        refreshReminders: Boolean = false,
        done: (String?) -> Unit = { it?.let { error -> messageState.value = error } },
        block: () -> Unit,
    ) {
        viewModelScope.launch {
            val error = withContext(Dispatchers.IO) {
                runCatching(block).exceptionOrNull()?.let { it.message ?: it.toString() }
            }
            if (refreshReminders) withContext(Dispatchers.IO) { Reminders.refresh(app) }
            done(error)
            reload()
        }
    }

    // ----- schedule -----

    override fun saveClass(record: ClassRecord, done: (String?) -> Unit) =
        change(refreshReminders = true, done = done) { core.saveClass(record) }

    override fun deleteClass(id: Long) = change(refreshReminders = true) { core.deleteClass(id) }

    override fun saveOneOff(record: OneOffRecord, done: (String?) -> Unit) =
        change(refreshReminders = true, done = done) { core.saveOneOff(record) }

    override fun setOneOffDone(record: OneOffRecord, done: Boolean) =
        change(refreshReminders = true) { core.saveOneOff(record.copy(done = done)) }

    override fun deleteOneOff(id: Long) = change(refreshReminders = true) { core.deleteOneOff(id) }

    override fun showWeek(monday: LocalDate) {
        state.value = state.value.copy(weekStart = monday)
        reload()
    }

    // ----- tasks -----

    override fun saveTask(record: TaskRecord, done: (String?) -> Unit) =
        change(refreshReminders = true, done = done) { core.saveTask(record) }

    override fun setTaskDone(id: Long, done: Boolean) =
        change(refreshReminders = true) { core.setTaskDone(id, done) }

    override fun deleteTask(id: Long) = change(refreshReminders = true) { core.deleteTask(id) }

    // ----- notes -----

    override fun saveNote(record: NoteRecord, saved: (Long) -> Unit) {
        viewModelScope.launch {
            val id = withContext(Dispatchers.IO) { runCatching { core.saveNote(record) } }
            id.onSuccess(saved).onFailure { messageState.value = it.message }
            reload()
        }
    }

    override fun deleteNote(id: Long) = change { core.deleteNote(id) }

    // ----- spending -----

    override fun showMonth(month: YearMonth) {
        state.value = state.value.copy(month = month)
        reload()
    }

    override fun saveEntry(record: EntryRecord, done: (String?) -> Unit) =
        change(done = done) {
            core.saveEntry(record)
            Settings.set(core, "spending.last_category", record.categoryId.toString())
        }

    override fun deleteEntry(id: Long) = change { core.deleteEntry(id) }

    override fun addCategory(name: String) = change { core.addCategory(name) }

    override fun setBudget(categoryId: Long, cents: Long?) = change { core.setBudget(categoryId, cents) }

    override fun countEntries(categoryId: Long, counted: (Long) -> Unit) {
        viewModelScope.launch {
            counted(withContext(Dispatchers.IO) { runCatching { core.categoryEntryCount(categoryId) }.getOrDefault(0) })
        }
    }

    override fun deleteCategory(categoryId: Long) = change { core.deleteCategory(categoryId) }

    // ----- focus -----

    override fun setSubject(subject: String) {
        state.value = state.value.copy(subject = subject)
    }

    override fun toggleTimer() {
        val subject = state.value.subject
        viewModelScope.launch(Dispatchers.IO) { FocusTimer.toggle(app, subject) }
    }

    override fun resetTimer() = change { FocusTimer.reset(app) }

    override fun skipPhase() = change { FocusTimer.skip(app) }

    override fun saveFocus(settings: FocusSettings) = change { FocusTimer.saveSettings(app, settings) }

    // ----- settings and data -----

    override fun setTheme(choice: ThemeChoice) {
        state.value = state.value.copy(theme = choice)
        change { Settings.set(core, "mobile.theme", choice.id) }
    }

    override fun setReminders(preferences: ReminderPreferences) {
        state.value = state.value.copy(reminders = preferences)
        change { Reminders.savePreferences(app, preferences) }
    }

    override fun backUpNow() = change {
        core.backUpNow()
        messageState.value = "Backed up"
    }

    override fun restore(backup: BackupRecord) = change(refreshReminders = true) {
        core.importFrom(backup.path)
        messageState.value = "Restored. What was here before is backed up too."
    }

    override fun exportData(uri: Uri) = change {
        val file = File(app.cacheDir, "export.sqlite").apply { delete() }
        core.exportTo(file.path)
        copyToUri(file, uri)
        file.delete()
        messageState.value = "Exported. Import the file on your computer in Settings."
    }

    override fun importData(uri: Uri) = change(refreshReminders = true) {
        val file = File(app.cacheDir, "import.sqlite").apply { delete() }
        app.contentResolver.openInputStream(uri)?.use { input ->
            file.outputStream().use { input.copyTo(it) }
        } ?: error("Could not open that file")
        core.importFrom(file.path)
        file.delete()
        messageState.value = "Imported. What was here before is backed up too."
    }

    override fun exportCalendar(uri: Uri) = change {
        writeToUri(core.calendarIcs(), uri)
        messageState.value = "Calendar saved"
    }

    override fun exportCsv(uri: Uri) = change {
        val month = state.value.month
        writeToUri(core.exportCsv(month.year, month.monthValue.toUInt()), uri)
        messageState.value = "Spending saved"
    }

    private fun copyToUri(file: File, uri: Uri) {
        app.contentResolver.openOutputStream(uri)?.use { output ->
            file.inputStream().use { it.copyTo(output) }
        } ?: error("Could not write that file")
    }

    private fun writeToUri(text: String, uri: Uri) {
        app.contentResolver.openOutputStream(uri)?.use { it.write(text.toByteArray()) }
            ?: error("Could not write that file")
    }
}
