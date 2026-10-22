package dev.studydesk.app.reminders

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.content.edit
import dev.studydesk.app.Core
import dev.studydesk.app.Notifications
import dev.studydesk.app.Settings
import dev.studydesk.app.focus.FocusTimer
import dev.studydesk.core.ReminderPreferences

/**
 * Reminders on a phone: the core says when the next one may come due, one
 * alarm wakes the app then, and the core says what to show. Each reminder
 * is shown once, by its key.
 */
object Reminders {
    private const val PREFS = "reminders"
    private const val SHOWN = "shown"
    /** How many shown keys to remember; old ones can no longer come due. */
    private const val KEPT = 300

    fun preferences(context: Context): ReminderPreferences {
        val core = Core.get(context)
        return ReminderPreferences(
            classMinutes = Settings.int(core, "reminders.class_minutes", 5).toLong(),
            exams = Settings.flag(core, "reminders.exams", true),
            tasks = Settings.flag(core, "reminders.tasks", true),
        )
    }

    fun savePreferences(context: Context, preferences: ReminderPreferences) {
        val core = Core.get(context)
        Settings.set(core, "reminders.class_minutes", preferences.classMinutes.toString())
        Settings.setFlag(core, "reminders.exams", preferences.exams)
        Settings.setFlag(core, "reminders.tasks", preferences.tasks)
        refresh(context)
    }

    /** Shows what is due now, then sets the alarm for the next check. Call
     *  after anything on the schedule changes. */
    @Synchronized
    fun refresh(context: Context) {
        val core = Core.get(context)
        val prefs = preferences(context)
        val now = Core.moment()
        val due = runCatching { core.dueReminders(now, prefs) }.getOrDefault(emptyList())
        val store = context.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
        val shown = store.getString(SHOWN, "").orEmpty().split('\n').filter { it.isNotEmpty() }.toMutableList()
        for (reminder in due) {
            if (reminder.key in shown) continue
            shown += reminder.key
            Notifications.show(
                context,
                reminder.key.hashCode(),
                Notifications.builder(context, Notifications.REMINDERS, reminder.title, reminder.body).build(),
            )
        }
        store.edit { putString(SHOWN, shown.takeLast(KEPT).joinToString("\n")) }

        val next = runCatching { core.nextReminderCheck(now, prefs) }.getOrNull()
        schedule(context, next?.let { Core.parseMoment(it) })
    }

    private fun schedule(context: Context, at: java.time.LocalDateTime?) {
        val alarms = context.getSystemService(AlarmManager::class.java)
        val intent = PendingIntent.getBroadcast(
            context,
            1,
            Intent(context, ReminderReceiver::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )
        alarms.cancel(intent)
        if (at == null) return
        val millis = at.atZone(java.time.ZoneId.systemDefault()).toInstant().toEpochMilli()
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S || alarms.canScheduleExactAlarms()) {
            alarms.setExactAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, millis, intent)
        } else {
            // Without exact alarms Android may run it a few minutes late.
            alarms.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, millis, intent)
        }
    }
}

class ReminderReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Reminders.refresh(context)
    }
}

/** Alarms do not survive a restart; set them again. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED) return
        Reminders.refresh(context)
        FocusTimer.load(context)
    }
}
