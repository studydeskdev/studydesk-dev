import Foundation
import UserNotifications

enum Phase: Int {
    case work, shortBreak, longBreak

    var label: String {
        switch self {
        case .work: "Focus"
        case .shortBreak: "Short break"
        case .longBreak: "Long break"
        }
    }
}

/// How long each phase lasts, and the daily goal, under the desktop's keys.
struct FocusSettings: Equatable {
    var workMinutes = 25
    var shortMinutes = 5
    var longMinutes = 15
    var cycle = 4
    var dailyGoal = 120
    var autoStart = false

    func length(_ phase: Phase) -> TimeInterval {
        let minutes = switch phase {
        case .work: workMinutes
        case .shortBreak: shortMinutes
        case .longBreak: longMinutes
        }
        return TimeInterval(minutes * 60)
    }

    static func load(_ core: Studydesk) -> FocusSettings {
        func int(_ key: String, _ fallback: Int) -> Int { Store.read(core, key).flatMap { Int($0) } ?? fallback }
        return FocusSettings(
            workMinutes: int("pomodoro.work", 25 * 60) / 60,
            shortMinutes: int("pomodoro.short", 5 * 60) / 60,
            longMinutes: int("pomodoro.long", 15 * 60) / 60,
            cycle: int("pomodoro.cycle", 4),
            dailyGoal: int("focus.daily_goal", 120),
            autoStart: Store.read(core, "focus.auto_start") == "1"
        )
    }

    func save(_ core: Studydesk) {
        let values = [
            ("pomodoro.work", workMinutes * 60), ("pomodoro.short", shortMinutes * 60),
            ("pomodoro.long", longMinutes * 60), ("pomodoro.cycle", cycle), ("focus.daily_goal", dailyGoal),
        ]
        for (key, value) in values { try? core.setSetting(key: key, value: String(value)) }
        try? core.setSetting(key: "focus.auto_start", value: autoStart ? "1" : "0")
    }
}

/// The pomodoro timer. While running it keeps when the phase ends, so it is
/// right however long the app was closed; a notification says when it ends.
@MainActor
final class FocusTimer: ObservableObject {
    @Published private(set) var phase = Phase.work
    @Published private(set) var running = false
    /// When the phase ends, while running.
    @Published private(set) var endsAt = Date.distantPast
    /// What is left while paused.
    @Published private(set) var remaining: TimeInterval = 25 * 60
    /// The phase's full length as it started.
    @Published private(set) var total: TimeInterval = 25 * 60
    private var workDone = 0

    weak var store: Store?
    private let defaults = UserDefaults.standard
    private static let endNotification = "focus.end"

    init() {
        phase = Phase(rawValue: defaults.integer(forKey: "timer.phase")) ?? .work
        running = defaults.bool(forKey: "timer.running")
        endsAt = Date(timeIntervalSince1970: defaults.double(forKey: "timer.endsAt"))
        remaining = defaults.object(forKey: "timer.remaining") as? TimeInterval ?? 25 * 60
        total = defaults.object(forKey: "timer.total") as? TimeInterval ?? 25 * 60
        workDone = defaults.integer(forKey: "timer.workDone")
    }

    func left(at now: Date = .now) -> TimeInterval { running ? max(0, endsAt.timeIntervalSince(now)) : remaining }

    func progress(at now: Date = .now) -> Double { total <= 0 ? 0 : min(1, max(0, 1 - left(at: now) / total)) }

    private var settings: FocusSettings { store?.focus ?? FocusSettings() }

    private func save() {
        defaults.set(phase.rawValue, forKey: "timer.phase")
        defaults.set(running, forKey: "timer.running")
        defaults.set(endsAt.timeIntervalSince1970, forKey: "timer.endsAt")
        defaults.set(remaining, forKey: "timer.remaining")
        defaults.set(total, forKey: "timer.total")
        defaults.set(workDone, forKey: "timer.workDone")
        scheduleEnd()
    }

    func toggle(subject: String) {
        if running { pause() } else { start(subject: subject) }
    }

    func start(subject: String) {
        guard !running else { return }
        store?.set("focus.subject", subject.trimmingCharacters(in: .whitespaces))
        endsAt = Date.now.addingTimeInterval(remaining)
        running = true
        save()
    }

    func pause() {
        guard running else { return }
        remaining = left()
        running = false
        save()
    }

    /// Starts the phase over; focus already spent still counts.
    func reset() {
        if phase == .work { record(total - left()) }
        total = settings.length(phase)
        remaining = total
        running = false
        save()
        store?.reload()
    }

    /// Ends the phase now; focus already spent still counts.
    func skip() {
        advance(at: .now, elapsed: total - left(), notify: false)
        store?.reload()
    }

    /// Ends every phase whose time is up, as when the app comes back.
    func finishIfDue() {
        var changed = false
        while running && Date.now >= endsAt {
            advance(at: endsAt, elapsed: total, notify: false)
            changed = true
        }
        if changed { store?.reload() }
    }

    func settingsChanged() {
        if !running && remaining == total {
            total = settings.length(phase)
            remaining = total
            save()
        }
    }

    private func advance(at moment: Date, elapsed: TimeInterval, notify: Bool) {
        if phase == .work {
            record(elapsed)
            workDone += 1
        }
        let next: Phase = switch phase {
        case .work: workDone % max(settings.cycle, 1) == 0 ? .longBreak : .shortBreak
        case .shortBreak, .longBreak: .work
        }
        phase = next
        total = settings.length(next)
        remaining = total
        running = settings.autoStart
        endsAt = moment.addingTimeInterval(total)
        save()
    }

    private func record(_ elapsed: TimeInterval) {
        guard elapsed >= 60, let store else { return }
        try? store.core.recordFocus(seconds: UInt32(elapsed), subject: store.subject)
    }

    /// A notification at the end of a running phase; none while paused.
    private func scheduleEnd() {
        let center = UNUserNotificationCenter.current()
        center.removePendingNotificationRequests(withIdentifiers: [Self.endNotification])
        guard running else { return }
        let content = UNMutableNotificationContent()
        content.title = phase == .work ? "Pomodoro finished" : "Break is over"
        content.body = phase == .work ? "Time for a break." : "Ready for the next pomodoro?"
        content.sound = .default
        let trigger = UNTimeIntervalNotificationTrigger(timeInterval: max(1, endsAt.timeIntervalSinceNow), repeats: false)
        center.add(UNNotificationRequest(identifier: Self.endNotification, content: content, trigger: trigger))
    }
}

/// Reminders on iOS: notifications set ahead for the next moments the core
/// says something comes due, walked forward with its next check.
@MainActor
enum Reminders {
    /// iOS keeps at most 64 pending; leave room for the timer.
    private static let ahead = 50
    /// How far to look: a moment can come up that has nothing due, such as
    /// the morning check while a task is overdue, so the walk needs a limit.
    private static let horizon: TimeInterval = 30 * 24 * 3600
    private static let steps = 400
    private static let prefix = "reminder."

    static func requestPermission() {
        UNUserNotificationCenter.current().requestAuthorization(options: [.alert, .sound, .badge]) { _, _ in }
    }

    static func schedule(_ store: Store) {
        let center = UNUserNotificationCenter.current()
        let core = store.core
        let preferences = store.reminders
        var requests: [UNNotificationRequest] = []
        var seen = Set<String>()
        var at = Date.now
        // Whatever is due already, then each next moment in turn.
        if let due = try? core.dueReminders(at: Format.moment(at), preferences: preferences) {
            for reminder in due { seen.insert(reminder.key) }
        }
        let end = Date.now.addingTimeInterval(horizon)
        var step = 0
        while requests.count < ahead, step < steps, at < end,
              let next = (try? core.nextReminderCheck(at: Format.moment(at), preferences: preferences)) ?? nil {
            step += 1
            at = Format.date(moment: next)
            guard let due = try? core.dueReminders(at: next, preferences: preferences) else { break }
            for reminder in due where !seen.contains(reminder.key) {
                seen.insert(reminder.key)
                let content = UNMutableNotificationContent()
                content.title = reminder.title
                content.body = reminder.body
                content.sound = .default
                let parts = Format.calendar.dateComponents([.year, .month, .day, .hour, .minute], from: at)
                let trigger = UNCalendarNotificationTrigger(dateMatching: parts, repeats: false)
                requests.append(UNNotificationRequest(identifier: prefix + reminder.key, content: content, trigger: trigger))
            }
        }
        center.getPendingNotificationRequests { pending in
            let old = pending.map(\.identifier).filter { $0.hasPrefix(prefix) }
            center.removePendingNotificationRequests(withIdentifiers: old)
            for request in requests { center.add(request) }
        }
    }
}
