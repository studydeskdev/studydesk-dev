import Foundation
import SwiftUI

/// Dates and money as the screens show them, mirroring the core's wording.
enum Format {
    static let calendar = Calendar(identifier: .gregorian)

    private static func formatter(_ pattern: String) -> DateFormatter {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier: "en_GB")
        formatter.calendar = calendar
        formatter.dateFormat = pattern
        return formatter
    }

    private static let moment = formatter("yyyy-MM-dd'T'HH:mm")
    private static let dayText = formatter("yyyy-MM-dd")
    private static let time = formatter("HH:mm")
    private static let shortDay = formatter("EEE d MMM")
    private static let longDay = formatter("EEEE d MMMM")
    private static let weekday = formatter("EEEE")
    private static let monthTitle = formatter("MMMM yyyy")

    static func moment(_ date: Date) -> String { moment.string(from: date) }
    static func date(moment text: String) -> Date { moment.date(from: text) ?? .now }
    static func day(_ date: Date) -> String { dayText.string(from: date) }
    static func date(day text: String) -> Date { dayText.date(from: text) ?? .now }
    static func time(_ date: Date) -> String { time.string(from: date) }
    static func shortDay(_ date: Date) -> String { shortDay.string(from: date) }
    static func longDay(_ date: Date) -> String { longDay.string(from: date) }
    static func month(_ date: Date) -> String { monthTitle.string(from: date) }

    static func daysBetween(_ from: Date, _ to: Date) -> Int {
        calendar.dateComponents([.day], from: calendar.startOfDay(for: from), to: calendar.startOfDay(for: to)).day ?? 0
    }

    /// "Today", "Tomorrow", "In 3 days", as the core says it.
    static func relativeDay(_ day: Date, from today: Date = .now) -> String {
        let days = daysBetween(today, day)
        switch days {
        case 0: return "Today"
        case 1: return "Tomorrow"
        case -1: return "Yesterday"
        case 2...13: return "In \(days) days"
        case -13...(-2): return "\(-days) days ago"
        case let days where days > 0: return "In \(days / 7) weeks"
        default: return "\(-days / 7) weeks ago"
        }
    }

    /// The weekday within a week, else as [relativeDay].
    static func dayName(_ day: Date, from today: Date = .now) -> String {
        let days = daysBetween(today, day)
        return (2...6).contains(days) ? weekday.string(from: day) : relativeDay(day, from: today)
    }

    static func until(_ from: Date, _ to: Date) -> String {
        let minutes = max(0, Int(to.timeIntervalSince(from) / 60))
        switch minutes {
        case 0: return "now"
        case 1..<60: return "in \(minutes) min"
        case let m where m % 60 == 0: return "in \(m / 60) h"
        default: return "in \(minutes / 60) h \(minutes % 60) min"
        }
    }

    static func cents(_ cents: Int64) -> String { formatCents(cents: cents) }

    static func clock(_ seconds: TimeInterval) -> String {
        let total = Int(seconds.rounded(.up))
        return String(format: "%02d:%02d", total / 60, total % 60)
    }
}

/// Everything the screens show, read from the core in one go.
struct AppData {
    var now = Date.now
    var classes: [ClassRecord] = []
    var oneOffs: [OneOffRecord] = []
    var upcoming: [BlockRecord] = []
    var weekStart = Store.monday(of: .now)
    var week: [BlockRecord] = []
    var tasks: [TaskRecord] = []
    var notes: [NoteRecord] = []
    var month = Format.calendar.date(from: Format.calendar.dateComponents([.year, .month], from: .now)) ?? .now
    var categories: [CategoryRecord] = []
    var entries: [EntryRecord] = []
    var totals: [TotalRecord] = []
    var thisMonth: [TotalRecord] = []
    var todayMinutes = 0
    var weekBySubject: [SubjectMinutes] = []
    var days: [DayMinutes] = []
    var streak = 0
    var subjects: [String] = []
    var backups: [BackupRecord] = []

    var weekMinutes: Int { weekBySubject.reduce(0) { $0 + Int($1.minutes) } }
    var openTasks: Int { tasks.filter { $0.group != .done }.count }
}

/// The app's one store over the core: reads, writes, then reads again.
@MainActor
final class Store: ObservableObject {
    @Published private(set) var data = AppData()
    @Published var subject: String
    @Published var focus: FocusSettings
    @Published var reminders: ReminderPreferences
    @Published var theme: ThemeChoice
    /// A short message for the banner, such as where a file went.
    @Published var message: String?

    let core: Studydesk
    let timer: FocusTimer

    static let heatmapWeeks = 26

    init() {
        let folder = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("studydesk", isDirectory: true)
        // Opening only fails when the phone's storage does; nothing works then.
        core = try! Studydesk.open(folder: folder.path)
        timer = FocusTimer()
        subject = Store.read(core, "focus.subject") ?? ""
        focus = FocusSettings.load(core)
        reminders = ReminderPreferences(
            classMinutes: Store.read(core, "reminders.class_minutes").flatMap { Int64($0) } ?? 5,
            exams: Store.read(core, "reminders.exams") != "0",
            tasks: Store.read(core, "reminders.tasks") != "0"
        )
        theme = Store.read(core, "mobile.theme").flatMap { ThemeChoice(rawValue: $0) } ?? .system
        timer.store = self
        reload()
    }

    /// A setting the core keeps, shared with the desktop's keys.
    nonisolated static func read(_ core: Studydesk, _ key: String) -> String? {
        (try? core.setting(key: key)) ?? nil
    }

    static func monday(of date: Date) -> Date {
        var calendar = Format.calendar
        calendar.firstWeekday = 2
        return calendar.dateInterval(of: .weekOfYear, for: date)?.start ?? date
    }

    static func heatmapStart(_ today: Date) -> Date {
        Format.calendar.date(byAdding: .weekOfYear, value: -(heatmapWeeks - 1), to: monday(of: today)) ?? today
    }

    func reload() {
        var next = data
        let now = Date.now
        let today = Format.day(now)
        let calendar = Format.calendar
        let monthParts = calendar.dateComponents([.year, .month], from: next.month)
        let nowParts = calendar.dateComponents([.year, .month], from: now)
        do {
            next.now = now
            next.classes = try core.classes()
            next.oneOffs = try core.oneOffs()
            next.upcoming = try core.blocks(first: today, days: 8)
            next.week = try core.blocks(first: Format.day(next.weekStart), days: 7)
            next.tasks = try core.tasks()
            next.notes = try core.notes()
            next.categories = try core.categories()
            next.entries = try core.entries(year: Int32(monthParts.year ?? 2026), month: UInt32(monthParts.month ?? 1))
            next.totals = try core.totals(year: Int32(monthParts.year ?? 2026), month: UInt32(monthParts.month ?? 1))
            next.thisMonth = try core.totals(year: Int32(nowParts.year ?? 2026), month: UInt32(nowParts.month ?? 1))
            next.todayMinutes = try core.minutesBySubject(since: today).reduce(0) { $0 + Int($1.minutes) }
            let weekAgo = calendar.date(byAdding: .day, value: -6, to: now) ?? now
            next.weekBySubject = try core.minutesBySubject(since: Format.day(weekAgo))
            next.days = try core.minutesPerDay(since: Format.day(Store.heatmapStart(now)))
            next.streak = Int(try core.streak(goal: UInt32(focus.dailyGoal)))
            next.subjects = try core.subjects()
            next.backups = core.backups()
        } catch {
            message = "\(error)"
        }
        data = next
    }

    /// Runs a change, reports what went wrong, reads everything again.
    @discardableResult
    func change(rescheduleReminders: Bool = false, _ body: () throws -> Void) -> String? {
        var failure: String?
        do {
            try body()
        } catch let error as StudydeskError {
            switch error {
            case let .Database(message), let .Input(message), let .File(message): failure = message
            }
        } catch {
            failure = "\(error)"
        }
        if rescheduleReminders { Reminders.schedule(self) }
        reload()
        return failure
    }

    func showWeek(_ monday: Date) {
        data.weekStart = monday
        reload()
    }

    func showMonth(_ month: Date) {
        data.month = month
        reload()
    }

    func set(_ key: String, _ value: String) {
        try? core.setSetting(key: key, value: value)
    }

    func setTheme(_ choice: ThemeChoice) {
        theme = choice
        set("mobile.theme", choice.rawValue)
    }

    func setReminders(_ preferences: ReminderPreferences) {
        reminders = preferences
        set("reminders.class_minutes", String(preferences.classMinutes))
        set("reminders.exams", preferences.exams ? "1" : "0")
        set("reminders.tasks", preferences.tasks ? "1" : "0")
        Reminders.schedule(self)
    }

    func saveFocus(_ settings: FocusSettings) {
        focus = settings
        settings.save(core)
        timer.settingsChanged()
        reload()
    }
}
