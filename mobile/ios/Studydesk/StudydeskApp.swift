import SwiftUI

@main
struct StudydeskApp: App {
    @StateObject private var store = Store()
    @Environment(\.scenePhase) private var scenePhase

    var body: some Scene {
        WindowGroup {
            RootView()
                .environmentObject(store)
                .environmentObject(store.timer)
                .preferredColorScheme(store.theme.scheme)
                .onAppear { Reminders.requestPermission() }
        }
        .onChange(of: scenePhase) { _, phase in
            // The day may have changed, a phase may have ended.
            if phase == .active {
                store.timer.finishIfDue()
                store.reload()
                Reminders.schedule(store)
            }
        }
    }
}

/// The tab bar: Today, Schedule, Tasks, Focus and More.
struct RootView: View {
    @EnvironmentObject private var store: Store
    @EnvironmentObject private var timer: FocusTimer

    var body: some View {
        TabView {
            NavigationStack { TodayView() }
                .tabItem { Label("Today", systemImage: "sun.max") }
            NavigationStack { ScheduleView() }
                .tabItem { Label("Schedule", systemImage: "calendar") }
            NavigationStack { TasksView() }
                .tabItem { Label("Tasks", systemImage: "checkmark.circle") }
            NavigationStack { FocusView() }
                .tabItem { Label("Focus", systemImage: timer.running ? "timer.circle.fill" : "timer") }
            NavigationStack { MoreView() }
                .tabItem { Label("More", systemImage: "ellipsis") }
        }
        .modifier(Themed())
        .overlay(alignment: .bottom) { Banner() }
    }
}

/// A short message floating above the tab bar, such as where a file went.
struct Banner: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette

    var body: some View {
        if let message = store.message {
            Text(message)
                .font(Typeface.body)
                .foregroundStyle(palette.background)
                .padding(.horizontal, 16)
                .padding(.vertical, 12)
                .background(palette.ink, in: RoundedRectangle(cornerRadius: 12))
                .padding(.bottom, 64)
                .padding(.horizontal, 16)
                .transition(.move(edge: .bottom).combined(with: .opacity))
                .task(id: message) {
                    try? await Task.sleep(for: .seconds(4))
                    withAnimation { store.message = nil }
                }
                .onTapGesture { withAnimation { store.message = nil } }
        }
    }
}

struct TodayView: View {
    @EnvironmentObject private var store: Store
    @EnvironmentObject private var timer: FocusTimer
    @Environment(\.palette) private var palette

    private var greeting: String {
        switch Format.calendar.component(.hour, from: store.data.now) {
        case 5...11: "Good morning"
        case 12...17: "Good afternoon"
        default: "Good evening"
        }
    }

    var body: some View {
        let data = store.data
        Page {
            PageHeader(title: greeting, subtitle: Format.longDay(data.now))
            NextUpCard(blocks: data.upcoming, now: data.now)
            TodaysClassesCard(blocks: data.upcoming, now: data.now)
            FocusCard()
            DueSoonCard()
            MoneyCard()
        }
        .toolbar(.hidden, for: .navigationBar)
    }
}

func colour(of block: BlockRecord) -> Color {
    block.kind == .exam ? examColour : Color(hexString: block.colour)
}

private struct NextUpCard: View {
    @Environment(\.palette) private var palette
    let blocks: [BlockRecord]
    let now: Date

    var body: some View {
        let current = blocks.first { Format.date(moment: $0.start) <= now && now < Format.date(moment: $0.end) }
        let next = blocks.first { Format.date(moment: $0.start) > now }
        Card {
            if let shown = current ?? next {
                let isNow = shown == current
                let start = Format.date(moment: shown.start)
                let end = Format.date(moment: shown.end)
                let place = shown.room.isEmpty ? "" : " · \(shown.room)"
                Text(isNow ? "Now" : "Next")
                    .font(Typeface.geist(11, .semibold))
                    .foregroundStyle(.white)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 2)
                    .background(isNow ? palette.danger : palette.accent, in: Capsule())
                HStack(spacing: 10) {
                    RoundedRectangle(cornerRadius: 2).fill(colour(of: shown)).frame(width: 4, height: 26)
                    Text(shown.title).font(Typeface.geist(22, .semibold))
                }
                .padding(.top, 8)
                Group {
                    if isNow {
                        Text("Until \(Format.time(end))\(place)")
                    } else if Format.daysBetween(now, start) == 0 {
                        Text("At \(Format.time(start))\(place) · \(Format.until(now, start))")
                    } else {
                        Text("\(Format.dayName(start, from: now)) at \(Format.time(start))\(place)")
                    }
                }
                .foregroundStyle(palette.inkSoft)
                if isNow {
                    ProgressLine(fraction: now.timeIntervalSince(start) / max(1, end.timeIntervalSince(start)), tint: colour(of: shown))
                        .padding(.top, 10)
                    if let next {
                        let then = Format.date(moment: next.start)
                        Text("Then \(next.title) · \(Format.dayName(then, from: now)) at \(Format.time(then))")
                            .font(Typeface.caption)
                            .foregroundStyle(palette.inkSoft)
                            .padding(.top, 8)
                    }
                }
            } else {
                SectionTitle("Next up")
                Text("Nothing on the calendar this week.").foregroundStyle(palette.inkSoft)
            }
        }
    }
}

private struct TodaysClassesCard: View {
    @Environment(\.palette) private var palette
    let blocks: [BlockRecord]
    let now: Date

    var body: some View {
        let today = blocks.filter { Format.daysBetween(now, Format.date(moment: $0.start)) == 0 }
        Card {
            SectionTitle("Today")
            if today.isEmpty {
                Text("No classes today.").foregroundStyle(palette.inkSoft)
            }
            ForEach(today, id: \.self) { block in
                let start = Format.date(moment: block.start)
                let end = Format.date(moment: block.end)
                HStack(spacing: 10) {
                    Text(Format.time(start)).font(Typeface.mono(13)).foregroundStyle(palette.inkSoft).frame(width: 48, alignment: .leading)
                    RoundedRectangle(cornerRadius: 2).fill(colour(of: block)).frame(width: 3, height: 30)
                    VStack(alignment: .leading) {
                        Text(block.title)
                        Text("\(Format.time(start))–\(Format.time(end))\(block.room.isEmpty ? "" : " · \(block.room)")")
                            .font(Typeface.caption)
                            .foregroundStyle(palette.inkSoft)
                    }
                }
                .opacity(end <= now ? 0.45 : 1)
                .padding(.vertical, 4)
            }
        }
    }
}

private struct FocusCard: View {
    @EnvironmentObject private var store: Store
    @EnvironmentObject private var timer: FocusTimer
    @Environment(\.palette) private var palette

    var body: some View {
        let goal = max(store.focus.dailyGoal, 1)
        let fraction = Double(store.data.todayMinutes) / Double(goal)
        Card {
            SectionTitle("Focus")
            HStack(spacing: 16) {
                Ring(fraction: fraction, colour: fraction >= 1 ? palette.free : palette.accent, size: 76, width: 7) {
                    Text("\(Int(fraction * 100))%").font(Typeface.mono(13))
                }
                VStack(alignment: .leading, spacing: 4) {
                    Text("\(store.data.todayMinutes) of \(goal) min").font(Typeface.geist(18, .semibold))
                    Text(store.data.streak == 0 ? "No streak yet" : store.data.streak == 1 ? "1 day streak" : "\(store.data.streak) day streak")
                        .font(Typeface.caption)
                        .foregroundStyle(palette.inkSoft)
                    Pill(title: timer.running ? "Pause" : "Start focus", style: .accent, small: true) {
                        timer.toggle(subject: store.subject)
                    }
                    .padding(.top, 4)
                }
            }
        }
    }
}

private struct DueSoonCard: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette

    var body: some View {
        let data = store.data
        let tasks = data.tasks.filter { $0.group == .overdue || $0.group == .today }
        let soon = data.now.addingTimeInterval(14 * 24 * 3600)
        let exams = data.oneOffs.filter { !$0.done && Format.date(moment: $0.end) >= data.now && Format.date(moment: $0.start) <= soon }
        Card {
            SectionTitle("Due soon")
            if tasks.isEmpty && exams.isEmpty {
                Text("Nothing due soon.").foregroundStyle(palette.inkSoft)
            }
            ForEach(tasks, id: \.self) { task in
                HStack(spacing: 10) {
                    RoundCheck(checked: task.done) { done in
                        if let id = task.id { store.change(rescheduleReminders: true) { try store.core.setTaskDone(id: id, done: done) } }
                    }
                    Text(task.title)
                    Spacer()
                    if let due = task.due.map(Format.date(day:)) {
                        Text(Format.relativeDay(due, from: data.now))
                            .font(Typeface.caption)
                            .foregroundStyle(task.group == .overdue ? palette.danger : palette.inkSoft)
                    }
                }
            }
            ForEach(exams, id: \.self) { exam in
                let start = Format.date(moment: exam.start)
                HStack(spacing: 10) {
                    Circle().fill(examColour).frame(width: 8, height: 8).frame(width: 28)
                    Text(exam.title)
                    Spacer()
                    Text("\(Format.relativeDay(start, from: data.now)) \(Format.time(start))")
                        .font(Typeface.caption)
                        .foregroundStyle(palette.inkSoft)
                }
                .padding(.vertical, 6)
            }
        }
    }
}

private struct MoneyCard: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette

    var body: some View {
        let spent = store.data.thisMonth.reduce(Int64(0)) { $0 + $1.spentCents }
        let budget = store.data.thisMonth.reduce(Int64(0)) { $0 + ($1.budgetCents ?? 0) }
        Card {
            SectionTitle("This month")
            Figure(caption: "Spent", value: Format.cents(spent))
            if budget > 0 {
                let over = spent > budget
                ProgressLine(fraction: Double(spent) / Double(budget), tint: over ? palette.danger : palette.accent)
                    .padding(.top, 10)
                Text(over ? "\(Format.cents(spent - budget)) over budget" : "\(Format.cents(budget - spent)) left of \(Format.cents(budget))")
                    .font(Typeface.caption)
                    .foregroundStyle(over ? palette.danger : palette.inkSoft)
                    .padding(.top, 4)
            } else {
                Text("Set budgets in Spending to see what is left.").font(Typeface.caption).foregroundStyle(palette.inkSoft)
            }
        }
    }
}
