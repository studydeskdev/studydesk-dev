package dev.studydesk.app.ui

import java.time.LocalDate
import java.time.LocalDateTime
import java.time.LocalTime
import java.time.format.DateTimeFormatter
import java.time.temporal.ChronoUnit

/**
 * Words and numbers as the screens show them. These mirror the core's own
 * wording, in plain Kotlin, so screens draw without the native library.
 */
object Format {
    private val time = DateTimeFormatter.ofPattern("HH:mm")
    private val shortDay = DateTimeFormatter.ofPattern("EEE d MMM")
    private val longDay = DateTimeFormatter.ofPattern("EEEE d MMMM")
    private val weekday = DateTimeFormatter.ofPattern("EEEE")

    fun time(value: LocalDateTime): String = value.format(time)

    fun time(value: LocalTime): String = value.format(time)

    fun shortDay(value: LocalDate): String = value.format(shortDay)

    fun longDay(value: LocalDate): String = value.format(longDay)

    /** "Today", "Tomorrow", "In 3 days", as the core says it. */
    fun relativeDay(day: LocalDate, today: LocalDate): String {
        val days = ChronoUnit.DAYS.between(today, day)
        return when {
            days == 0L -> "Today"
            days == 1L -> "Tomorrow"
            days == -1L -> "Yesterday"
            days in 2..13 -> "In $days days"
            days in -13..-2 -> "${-days} days ago"
            days > 0 -> "In ${days / 7} weeks"
            else -> "${-days / 7} weeks ago"
        }
    }

    /** Today and tomorrow by name, the weekday within a week, then relative. */
    fun dayName(day: LocalDate, today: LocalDate): String {
        val days = ChronoUnit.DAYS.between(today, day)
        return if (days in 2..6) day.format(weekday) else relativeDay(day, today)
    }

    /** "in 45 min", "in 2 h 5 min". */
    fun until(from: LocalDateTime, to: LocalDateTime): String {
        val minutes = ChronoUnit.MINUTES.between(from, to).coerceAtLeast(0)
        return when {
            minutes == 0L -> "now"
            minutes < 60 -> "in $minutes min"
            minutes % 60 == 0L -> "in ${minutes / 60} h"
            else -> "in ${minutes / 60} h ${minutes % 60} min"
        }
    }

    /** Cents as "€12.50", as the core formats them. */
    fun cents(cents: Long): String {
        val sign = if (cents < 0) "-" else ""
        val abs = kotlin.math.abs(cents)
        return "$sign€${abs / 100}.${(abs % 100).toString().padStart(2, '0')}"
    }

    /** Reads "12", "12.5", "12,50" or "€12.50" as cents, as the core does. */
    fun parseCents(text: String): Long? {
        val cleaned = text.trim().removePrefix("€").trim().replace(',', '.')
        if (cleaned.isEmpty() || !cleaned.all { it.isDigit() || it == '.' }) return null
        val parts = cleaned.split('.')
        if (parts.size > 2) return null
        val euros = parts[0].ifEmpty { "0" }.toLongOrNull() ?: return null
        val centsText = parts.getOrElse(1) { "" }
        if (centsText.length > 2) return null
        val cents = when (centsText.length) {
            0 -> 0L
            1 -> centsText.toLong() * 10
            else -> centsText.toLong()
        }
        return euros * 100 + cents
    }

    fun minutes(minutes: Int): String = "$minutes min"

    /** "mm:ss" for the timer. */
    fun clock(millis: Long): String {
        val seconds = (millis + 999) / 1000
        return "%02d:%02d".format(seconds / 60, seconds % 60)
    }

    fun moment(text: String): LocalDateTime = LocalDateTime.parse(text)

    fun day(text: String): LocalDate = LocalDate.parse(text)

    fun timeOfDay(text: String): LocalTime = LocalTime.parse(text)
}
