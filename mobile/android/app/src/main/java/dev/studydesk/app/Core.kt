package dev.studydesk.app

import android.content.Context
import dev.studydesk.core.Studydesk
import java.io.File
import java.time.LocalDateTime
import java.time.format.DateTimeFormatter

/**
 * The one shared core for the whole app: the screens, the timer and the
 * reminder alarms all read and write the same database through it.
 */
object Core {
    @Volatile private var instance: Studydesk? = null

    fun get(context: Context): Studydesk =
        instance ?: synchronized(this) {
            instance ?: Studydesk.open(folder(context).path).also { instance = it }
        }

    /** Where the database and its backups live, inside the app's own files. */
    fun folder(context: Context): File = File(context.applicationContext.filesDir, "studydesk")

    private val momentFormat = DateTimeFormatter.ofPattern("yyyy-MM-dd'T'HH:mm")

    /** A moment as the core reads it: `2026-10-22T09:30`. */
    fun moment(value: LocalDateTime = LocalDateTime.now()): String = value.format(momentFormat)

    fun parseMoment(text: String): LocalDateTime = LocalDateTime.parse(text)
}

/** Reading and writing the settings the core keeps, shared with the desktop. */
object Settings {
    fun string(core: Studydesk, key: String): String? = runCatching { core.setting(key) }.getOrNull()

    fun int(core: Studydesk, key: String, default: Int): Int = string(core, key)?.toIntOrNull() ?: default

    fun flag(core: Studydesk, key: String, default: Boolean): Boolean =
        string(core, key)?.let { it == "1" } ?: default

    fun set(core: Studydesk, key: String, value: String) {
        runCatching { core.setSetting(key, value) }
    }

    fun setFlag(core: Studydesk, key: String, on: Boolean) = set(core, key, if (on) "1" else "0")
}
