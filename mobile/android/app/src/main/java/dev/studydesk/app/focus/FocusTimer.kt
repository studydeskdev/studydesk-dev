package dev.studydesk.app.focus

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.content.edit
import dev.studydesk.app.Core
import dev.studydesk.app.Notifications
import dev.studydesk.app.Settings
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow

enum class Phase(val label: String) {
    Work("Focus"),
    ShortBreak("Short break"),
    LongBreak("Long break"),
}

/** How long each phase lasts, and the daily goal. Stored with the desktop's keys. */
data class FocusSettings(
    val workMinutes: Int = 25,
    val shortMinutes: Int = 5,
    val longMinutes: Int = 15,
    /** Focus phases before a long break. */
    val cycle: Int = 4,
    val dailyGoal: Int = 120,
    val autoStart: Boolean = false,
) {
    fun lengthMs(phase: Phase): Long = 60_000L * when (phase) {
        Phase.Work -> workMinutes
        Phase.ShortBreak -> shortMinutes
        Phase.LongBreak -> longMinutes
    }
}

/**
 * The timer at one moment. While running it keeps when the phase ends, on
 * the wall clock, so it is right however long the app was asleep.
 */
data class TimerSnapshot(
    val phase: Phase = Phase.Work,
    val running: Boolean = false,
    /** When the phase ends, in epoch milliseconds, while running. */
    val endsAt: Long = 0,
    /** What is left while paused. */
    val remainingMs: Long = 25 * 60_000L,
    /** The phase's full length as it started. */
    val totalMs: Long = 25 * 60_000L,
    val workDone: Int = 0,
) {
    fun remaining(now: Long): Long = if (running) (endsAt - now).coerceAtLeast(0) else remainingMs

    fun elapsed(now: Long): Long = totalMs - remaining(now)

    fun progress(now: Long): Float = if (totalMs <= 0) 0f else (elapsed(now).toFloat() / totalMs).coerceIn(0f, 1f)

    /** Whether anything has happened in this phase, so the timer shows. */
    val active: Boolean get() = running || remainingMs < totalMs
}

/**
 * The pomodoro timer, shared by the screens, the notification and the alarm
 * that ends a phase. Its state is saved, so it survives Android closing the
 * app.
 */
object FocusTimer {
    private const val PREFS = "focus-timer"
    private const val MIN_RECORDED_MS = 60_000L

    private val state = MutableStateFlow(TimerSnapshot())
    val snapshot: StateFlow<TimerSnapshot> = state
    private var loaded = false

    fun settings(context: Context): FocusSettings {
        val core = Core.get(context)
        return FocusSettings(
            workMinutes = Settings.int(core, "pomodoro.work", 25 * 60) / 60,
            shortMinutes = Settings.int(core, "pomodoro.short", 5 * 60) / 60,
            longMinutes = Settings.int(core, "pomodoro.long", 15 * 60) / 60,
            cycle = Settings.int(core, "pomodoro.cycle", 4),
            dailyGoal = Settings.int(core, "focus.daily_goal", 120),
            autoStart = Settings.flag(core, "focus.auto_start", false),
        )
    }

    fun saveSettings(context: Context, settings: FocusSettings) {
        val core = Core.get(context)
        Settings.set(core, "pomodoro.work", (settings.workMinutes * 60).toString())
        Settings.set(core, "pomodoro.short", (settings.shortMinutes * 60).toString())
        Settings.set(core, "pomodoro.long", (settings.longMinutes * 60).toString())
        Settings.set(core, "pomodoro.cycle", settings.cycle.toString())
        Settings.set(core, "focus.daily_goal", settings.dailyGoal.toString())
        Settings.setFlag(core, "focus.auto_start", settings.autoStart)
        // A stopped, untouched phase takes the new length at once.
        val now = state.value
        if (!now.active) {
            val length = settings.lengthMs(now.phase)
            update(context, now.copy(remainingMs = length, totalMs = length))
        }
    }

    @Synchronized
    fun load(context: Context) {
        if (loaded) return
        loaded = true
        val prefs = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val length = settings(context).lengthMs(Phase.Work)
        state.value = TimerSnapshot(
            phase = Phase.entries.getOrElse(prefs.getInt("phase", 0)) { Phase.Work },
            running = prefs.getBoolean("running", false),
            endsAt = prefs.getLong("endsAt", 0),
            remainingMs = prefs.getLong("remaining", length),
            totalMs = prefs.getLong("total", length),
            workDone = prefs.getInt("workDone", 0),
        )
        finishIfDue(context)
        // Still running: put its alarm and notification back, as after a
        // restart.
        if (state.value.running) update(context, state.value)
    }

    @Synchronized
    private fun update(context: Context, next: TimerSnapshot) {
        state.value = next
        context.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit {
            putInt("phase", next.phase.ordinal)
            putBoolean("running", next.running)
            putLong("endsAt", next.endsAt)
            putLong("remaining", next.remainingMs)
            putLong("total", next.totalMs)
            putInt("workDone", next.workDone)
        }
        scheduleEnd(context, next)
        showOngoing(context, next)
    }

    fun start(context: Context, subject: String) {
        load(context)
        val now = state.value
        if (now.running) return
        Settings.set(Core.get(context), "focus.subject", subject.trim())
        update(context, now.copy(running = true, endsAt = System.currentTimeMillis() + now.remainingMs))
    }

    fun pause(context: Context) {
        val now = state.value
        if (!now.running) return
        update(context, now.copy(running = false, remainingMs = now.remaining(System.currentTimeMillis())))
    }

    fun toggle(context: Context, subject: String) {
        if (state.value.running) pause(context) else start(context, subject)
    }

    /** Starts the phase over. Focus time already spent still counts. */
    fun reset(context: Context) {
        val now = state.value
        if (now.phase == Phase.Work) record(context, now.elapsed(System.currentTimeMillis()))
        val length = settings(context).lengthMs(now.phase)
        update(context, now.copy(running = false, remainingMs = length, totalMs = length))
    }

    /** Ends the phase now. Focus time already spent still counts. */
    fun skip(context: Context) {
        advance(context, state.value, System.currentTimeMillis(), notify = false)
    }

    /** Ends the phase if its time is up: on opening the app, and from the alarm. */
    @Synchronized
    fun finishIfDue(context: Context) {
        val now = state.value
        val clock = System.currentTimeMillis()
        if (now.running && clock >= now.endsAt) {
            advance(context, now, clock, notify = true)
        }
    }

    @Synchronized
    private fun advance(context: Context, from: TimerSnapshot, clock: Long, notify: Boolean) {
        val settings = settings(context)
        var workDone = from.workDone
        if (from.phase == Phase.Work) {
            record(context, from.elapsed(clock))
            workDone += 1
        }
        val next = when (from.phase) {
            Phase.Work -> if (workDone % settings.cycle.coerceAtLeast(1) == 0) Phase.LongBreak else Phase.ShortBreak
            Phase.ShortBreak, Phase.LongBreak -> Phase.Work
        }
        val length = settings.lengthMs(next)
        val running = settings.autoStart
        update(
            context,
            TimerSnapshot(
                phase = next,
                running = running,
                endsAt = if (running) clock + length else 0,
                remainingMs = length,
                totalMs = length,
                workDone = workDone,
            ),
        )
        if (notify) {
            val (title, body) = when (from.phase) {
                Phase.Work -> "Pomodoro finished" to "Time for a break."
                else -> "Break is over" to "Ready for the next pomodoro?"
            }
            Notifications.show(
                context,
                PHASE_END_ID,
                Notifications.builder(context, Notifications.FOCUS, title, body).build(),
            )
        }
    }

    private fun record(context: Context, elapsedMs: Long) {
        if (elapsedMs < MIN_RECORDED_MS) return
        val core = Core.get(context)
        val subject = Settings.string(core, "focus.subject").orEmpty()
        runCatching { core.recordFocus((elapsedMs / 1000).toUInt(), subject) }
    }

    /** An alarm at the end of a running phase, so it ends even with the app closed. */
    private fun scheduleEnd(context: Context, snapshot: TimerSnapshot) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        val intent = PendingIntent.getBroadcast(
            context,
            0,
            Intent(context, FocusAlarmReceiver::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        alarms.cancel(intent)
        if (!snapshot.running) return
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, snapshot.endsAt, intent)
        } else {
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, snapshot.endsAt, intent)
        }
    }

    /** While running, a notification that counts down by itself. */
    private fun showOngoing(context: Context, snapshot: TimerSnapshot) {
        if (!snapshot.running) {
            Notifications.cancel(context, Notifications.TIMER_ID)
            return
        }
        val left = snapshot.endsAt - System.currentTimeMillis()
        val notification = Notifications.builder(context, Notifications.FOCUS, snapshot.phase.label, "Studydesk")
            .setOngoing(true)
            .setAutoCancel(false)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setUsesChronometer(true)
            .setChronometerCountDown(true)
            .setWhen(snapshot.endsAt)
            .setShowWhen(true)
            .setCategory(NotificationCompat.CATEGORY_STOPWATCH)
            // Gone when the phase ends; the alarm then says so.
            .setTimeoutAfter(left.coerceAtLeast(0))
            .build()
        Notifications.show(context, Notifications.TIMER_ID, notification)
    }

    private const val PHASE_END_ID = 2
}

/** Ends a focus phase or break when its alarm goes off. */
class FocusAlarmReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        FocusTimer.load(context)
        FocusTimer.finishIfDue(context)
    }
}
