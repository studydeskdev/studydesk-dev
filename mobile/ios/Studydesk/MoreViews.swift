import SwiftUI
import UniformTypeIdentifiers

struct FocusView: View {
    @EnvironmentObject private var store: Store
    @EnvironmentObject private var timer: FocusTimer
    @Environment(\.palette) private var palette
    @State private var settingsOpen = false

    var body: some View {
        let data = store.data
        let goal = max(store.focus.dailyGoal, 1)
        Page {
            PageHeader(title: "Focus") {
                Pill(title: "Settings", style: .secondary, small: true) { settingsOpen = true }
            }
            Field(placeholder: "What are you working on?", text: $store.subject)
            let typed = store.subject.trimmingCharacters(in: .whitespaces).lowercased()
            let picks = data.subjects.filter { $0.lowercased() != typed && $0.lowercased().hasPrefix(typed) }.prefix(6)
            if !picks.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 4) {
                        ForEach(Array(picks), id: \.self) { name in Chip(title: name, selected: true) { store.subject = name } }
                    }
                }
            }
            TimelineView(.periodic(from: .now, by: 0.25)) { context in
                let colour = timer.phase == .work ? palette.accent : palette.free
                Ring(fraction: timer.progress(at: context.date), colour: colour, size: 260, width: 8) {
                    VStack(spacing: 4) {
                        Text(Format.clock(timer.left(at: context.date))).font(Typeface.mono(56))
                        Text(timer.phase.label).font(Typeface.label).foregroundStyle(colour)
                    }
                }
                .frame(maxWidth: .infinity)
                .onChange(of: timer.left(at: context.date) == 0) { _, done in if done { timer.finishIfDue() } }
            }
            .padding(.vertical, 12)
            HStack(spacing: 8) {
                Spacer()
                Pill(title: timer.running ? "Pause" : "Start", style: .accent) { timer.toggle(subject: store.subject) }
                    .frame(width: 128)
                Pill(title: "Reset", style: .secondary) { timer.reset() }
                Pill(title: "Skip", style: .secondary) { timer.skip() }
                Spacer()
            }
            Card {
                HStack {
                    Figure(caption: "Today", value: "\(data.todayMinutes) min").frame(maxWidth: .infinity, alignment: .leading)
                    Figure(caption: "Last 7 days", value: "\(data.weekMinutes) min").frame(maxWidth: .infinity, alignment: .leading)
                    Figure(caption: "Streak", value: data.streak == 1 ? "1 day" : "\(data.streak) days").frame(maxWidth: .infinity, alignment: .leading)
                }
                let reached = data.todayMinutes >= goal
                ProgressLine(fraction: Double(data.todayMinutes) / Double(goal), tint: reached ? palette.free : palette.accent)
                    .padding(.top, 14)
                Text(reached ? "Daily goal of \(goal) min reached" : "\(goal - data.todayMinutes) min to go to the daily goal of \(goal) min")
                    .font(Typeface.caption).foregroundStyle(palette.inkSoft).padding(.top, 4)
                if !data.weekBySubject.isEmpty {
                    SectionTitle("By subject").padding(.top, 18)
                    let most = max(data.weekBySubject.map { Int($0.minutes) }.max() ?? 1, 1)
                    ForEach(data.weekBySubject, id: \.self) { row in
                        HStack {
                            Text(row.subject.isEmpty ? "No subject" : row.subject).lineLimit(1).frame(width: 120, alignment: .leading)
                            ProgressLine(fraction: Double(row.minutes) / Double(most), tint: palette.accent)
                            Text("\(row.minutes) min").font(Typeface.caption).foregroundStyle(palette.inkSoft).frame(width: 60, alignment: .trailing)
                        }
                        .padding(.vertical, 4)
                    }
                }
            }
            Card { Heatmap() }
        }
        .toolbar(.hidden, for: .navigationBar)
        .sheet(isPresented: $settingsOpen) { FocusSettingsSheet(initial: store.focus) }
    }
}

/// Focus per day for half a year, a column a week, Monday on top.
private struct Heatmap: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette

    var body: some View {
        let today = Date.now
        let start = Store.heatmapStart(today)
        let byDay = Dictionary(store.data.days.map { ($0.day, Int($0.minutes)) }, uniquingKeysWith: +)
        let total = byDay.values.reduce(0, +)
        let goal = max(store.focus.dailyGoal, 1)
        SectionTitle(text: "Last six months") {
            Text("\(total / 60) h in all").font(Typeface.caption).foregroundStyle(palette.inkSoft)
        }
        Canvas { context, size in
            let weeks = Store.heatmapWeeks
            let gap: CGFloat = 3
            let cell = min((size.width - gap * CGFloat(weeks - 1)) / CGFloat(weeks), (size.height - gap * 6) / 7)
            let left = (size.width - (cell * CGFloat(weeks) + gap * CGFloat(weeks - 1))) / 2
            for week in 0..<weeks {
                for row in 0..<7 {
                    guard let day = Format.calendar.date(byAdding: .day, value: week * 7 + row, to: start), day <= today else { break }
                    let minutes = byDay[Format.day(day)] ?? 0
                    let colour = minutes == 0
                        ? palette.ink.opacity(0.07)
                        : palette.accent.opacity(0.25 * min(4, max(1, ceil(Double(minutes) / Double(goal) * 4))))
                    let rect = CGRect(x: left + CGFloat(week) * (cell + gap), y: CGFloat(row) * (cell + gap), width: cell, height: cell)
                    context.fill(Path(roundedRect: rect, cornerRadius: cell * 0.22), with: .color(colour))
                }
            }
        }
        .frame(height: 112)
    }
}

private struct FocusSettingsSheet: View {
    @EnvironmentObject private var store: Store
    @State private var settings: FocusSettings
    @State private var error: String?

    init(initial: FocusSettings) { _settings = State(initialValue: initial) }

    var body: some View {
        FormSheet(title: "Focus settings", error: $error, save: { store.saveFocus(settings); return true }) {
            Stepper("Focus: \(settings.workMinutes) min", value: $settings.workMinutes, in: 5...90, step: 5)
            Stepper("Short break: \(settings.shortMinutes) min", value: $settings.shortMinutes, in: 1...30)
            Stepper("Long break: \(settings.longMinutes) min", value: $settings.longMinutes, in: 5...60, step: 5)
            Stepper("Rounds before a long break: \(settings.cycle)", value: $settings.cycle, in: 1...12)
            Stepper("Daily goal: \(settings.dailyGoal) min", value: $settings.dailyGoal, in: 10...480, step: 10)
            Toggle("Start the next phase automatically", isOn: $settings.autoStart)
        }
    }
}

struct MoreView: View {
    @Environment(\.palette) private var palette

    var body: some View {
        Page {
            PageHeader(title: "More")
            Card(padding: 4) {
                link("Spending", "Expenses and budgets", "creditcard") { SpendingView() }
                link("Notes", "Searchable Markdown notes", "note.text") { NotesView() }
                link("Settings", "Theme, notifications and your data", "slider.horizontal.3") { SettingsView() }
            }
        }
        .toolbar(.hidden, for: .navigationBar)
    }

    private func link<Destination: View>(_ title: String, _ detail: String, _ icon: String, @ViewBuilder destination: @escaping () -> Destination) -> some View {
        NavigationLink {
            destination().modifier(Themed())
        } label: {
            Row {
                Image(systemName: icon).frame(width: 24).foregroundStyle(palette.ink)
                VStack(alignment: .leading) {
                    Text(title).foregroundStyle(palette.ink)
                    Text(detail).font(Typeface.caption).foregroundStyle(palette.inkSoft)
                }
                Spacer()
                Image(systemName: "chevron.right").font(.system(size: 13)).foregroundStyle(palette.inkSoft)
            }
        }
        .buttonStyle(.plain)
    }
}

struct SpendingView: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @State private var editing: EntryRecord?
    @State private var categoriesOpen = false
    @State private var exporting: TextFile?

    var body: some View {
        let data = store.data
        let calendar = Format.calendar
        Page {
            PageHeader(title: "Spending", subtitle: Format.month(data.month)) {
                Button { store.showMonth(calendar.date(byAdding: .month, value: -1, to: data.month) ?? data.month) } label: { Image(systemName: "chevron.left") }
                Button { store.showMonth(calendar.date(byAdding: .month, value: 1, to: data.month) ?? data.month) } label: { Image(systemName: "chevron.right") }
            }
            HStack(spacing: 8) {
                Pill(title: "Expense", small: true, systemImage: "plus") {
                    editing = EntryRecord(id: nil, cents: 0, categoryId: data.categories.first?.id ?? 0, note: "", day: Format.day(.now))
                }
                Pill(title: "Categories", style: .secondary, small: true) { categoriesOpen = true }
                Pill(title: "Export CSV", style: .secondary, small: true) {
                    let parts = calendar.dateComponents([.year, .month], from: data.month)
                    if let csv = try? store.core.exportCsv(year: Int32(parts.year ?? 2026), month: UInt32(parts.month ?? 1)) {
                        exporting = TextFile(text: csv)
                    }
                }
            }
            let spent = data.totals.reduce(Int64(0)) { $0 + $1.spentCents }
            let budgeted = data.totals.reduce(Int64(0)) { $0 + ($1.budgetCents ?? 0) }
            Card {
                HStack {
                    Figure(caption: "Spent", value: Format.cents(spent)).frame(maxWidth: .infinity, alignment: .leading)
                    if budgeted > 0 {
                        Figure(caption: "Left", value: Format.cents(budgeted - spent), colour: budgeted < spent ? palette.danger : nil)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
                if data.totals.contains(where: { $0.spentCents > 0 }) {
                    let most = max(data.totals.map(\.spentCents).max() ?? 1, 1)
                    HStack(alignment: .bottom, spacing: 0) {
                        ForEach(data.totals, id: \.self) { total in
                            VStack(spacing: 6) {
                                let over = (total.budgetCents ?? 0) > 0 && total.spentCents > (total.budgetCents ?? 0)
                                RoundedRectangle(cornerRadius: 6)
                                    .fill(over ? palette.danger : palette.accent)
                                    .frame(width: 36, height: max(2, 100 * CGFloat(total.spentCents) / CGFloat(most)))
                                Text(total.name).font(Typeface.caption).foregroundStyle(palette.inkSoft).lineLimit(1)
                            }
                            .frame(maxWidth: .infinity)
                        }
                    }
                    .frame(height: 130, alignment: .bottom)
                    .padding(.top, 18)
                }
            }
            SectionTitle("Budgets").padding(.top, 8)
            if data.totals.isEmpty {
                Card { EmptyNote("No categories yet", "Add a category to start tracking.") }
            } else {
                Card {
                    ForEach(data.totals, id: \.self) { total in
                        HStack {
                            Text(total.name)
                            Spacer()
                            Text(total.budgetCents.map { "\(Format.cents(total.spentCents)) of \(Format.cents($0))" } ?? "\(Format.cents(total.spentCents)) · no budget")
                                .font(Typeface.caption).foregroundStyle(palette.inkSoft)
                        }
                        .padding(.top, 8)
                        if let budget = total.budgetCents, budget > 0 {
                            ProgressLine(fraction: Double(total.spentCents) / Double(budget), tint: total.spentCents > budget ? palette.danger : palette.accent)
                                .padding(.top, 6)
                        }
                    }
                }
            }
            SectionTitle("Expenses").padding(.top, 8)
            if data.entries.isEmpty {
                Card { EmptyNote("Nothing spent yet", "Add an expense to see it here.") }
            } else {
                Card(padding: 4) {
                    ForEach(data.entries) { entry in
                        Row {
                            Text(Format.shortDay(Format.date(day: entry.day)).split(separator: " ").dropFirst().joined(separator: " "))
                                .font(Typeface.mono(13)).foregroundStyle(palette.inkSoft).frame(width: 52, alignment: .leading)
                            VStack(alignment: .leading) {
                                Text(entry.note.isEmpty ? "Expense" : entry.note)
                                Text(data.categories.first { $0.id == entry.categoryId }?.name ?? "—").font(Typeface.caption).foregroundStyle(palette.inkSoft)
                            }
                            Spacer()
                            Text(Format.cents(entry.cents)).font(Typeface.mono(15))
                            Button {
                                if let id = entry.id { store.change { try store.core.deleteEntry(id: id) } }
                            } label: { Image(systemName: "trash").foregroundStyle(palette.inkSoft) }
                            .buttonStyle(.plain)
                        }
                        .onTapGesture { editing = entry }
                    }
                }
            }
        }
        .navigationTitle("")
        .sheet(item: $editing) { entry in ExpenseSheet(initial: entry) }
        .sheet(isPresented: $categoriesOpen) { CategoriesSheet() }
        .fileExporter(isPresented: Binding(get: { exporting != nil }, set: { if !$0 { exporting = nil } }),
                      document: exporting, contentType: .commaSeparatedText, defaultFilename: "spending.csv") { _ in }
    }
}

private struct ExpenseSheet: View {
    @EnvironmentObject private var store: Store
    @State private var amount: String
    @State private var categoryId: Int64
    @State private var day: Date
    @State private var note: String
    @State private var error: String?
    let initial: EntryRecord

    init(initial: EntryRecord) {
        self.initial = initial
        _amount = State(initialValue: initial.id == nil ? "" : String(Format.cents(initial.cents).dropFirst()))
        _categoryId = State(initialValue: initial.categoryId)
        _day = State(initialValue: Format.date(day: initial.day))
        _note = State(initialValue: initial.note)
    }

    var body: some View {
        FormSheet(title: initial.id == nil ? "New expense" : "Edit expense", saveLabel: initial.id == nil ? "Add" : "Save", error: $error, save: save) {
            TextField("€0.00", text: $amount).keyboardType(.decimalPad).font(Typeface.figure)
            Picker("Category", selection: $categoryId) {
                ForEach(store.data.categories, id: \.id) { Text($0.name).tag($0.id) }
            }
            DatePicker("Date", selection: $day, displayedComponents: .date)
            TextField("Note (optional)", text: $note)
        }
    }

    private func save() -> Bool {
        guard let cents = parseAmount(text: amount) else {
            error = "The amount looks like 12.50"
            return false
        }
        guard store.data.categories.contains(where: { $0.id == categoryId }) else {
            error = "Add a category first"
            return false
        }
        let entry = EntryRecord(id: initial.id, cents: cents, categoryId: categoryId, note: note, day: Format.day(day))
        error = store.change { _ = try store.core.saveEntry(entry: entry) }
        return error == nil
    }
}

private struct CategoriesSheet: View {
    @EnvironmentObject private var store: Store
    @Environment(\.dismiss) private var dismiss
    @State private var name = ""
    @State private var budgets: [Int64: String] = [:]
    @State private var deleting: (CategoryRecord, Int64)?

    var body: some View {
        NavigationStack {
            Form {
                ForEach(store.data.categories, id: \.id) { category in
                    HStack {
                        Text(category.name)
                        Spacer()
                        TextField("Budget", text: Binding(
                            get: { budgets[category.id] ?? category.budgetCents.map { String(Format.cents($0).dropFirst()) } ?? "" },
                            set: { budgets[category.id] = $0 }
                        ))
                        .keyboardType(.decimalPad)
                        .multilineTextAlignment(.trailing)
                        .frame(width: 90)
                        .onSubmit { setBudget(category) }
                        Button("Set") { setBudget(category) }.buttonStyle(.borderless)
                    }
                    .swipeActions {
                        Button("Delete", role: .destructive) {
                            deleting = (category, (try? store.core.categoryEntryCount(categoryId: category.id)) ?? 0)
                        }
                    }
                }
                HStack {
                    TextField("New category", text: $name)
                    Button("Add") {
                        store.change { _ = try store.core.addCategory(name: name) }
                        name = ""
                    }
                    .disabled(name.trimmingCharacters(in: .whitespaces).isEmpty)
                }
            }
            .navigationTitle("Categories")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar { ToolbarItem(placement: .confirmationAction) { Button("Done") { dismiss() } } }
            .alert(
                "Delete \(deleting?.0.name ?? "")?",
                isPresented: Binding(get: { deleting != nil }, set: { if !$0 { deleting = nil } }),
                presenting: deleting
            ) { pair in
                Button("Delete", role: .destructive) { store.change { try store.core.deleteCategory(categoryId: pair.0.id) } }
            } message: { pair in
                Text(pair.1 == 0 ? "It has no expenses." : pair.1 == 1 ? "Its 1 expense is deleted with it." : "Its \(pair.1) expenses are deleted with it.")
            }
        }
        .modifier(Themed())
    }

    private func setBudget(_ category: CategoryRecord) {
        let text = budgets[category.id] ?? ""
        let cents = text.trimmingCharacters(in: .whitespaces).isEmpty ? nil : parseAmount(text: text)
        store.change { try store.core.setBudget(categoryId: category.id, budgetCents: cents) }
    }
}

struct NotesView: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @State private var search = ""

    var body: some View {
        let needle = search.trimmingCharacters(in: .whitespaces).lowercased()
        let shown = store.data.notes.filter { needle.isEmpty || $0.title.lowercased().contains(needle) || $0.body.lowercased().contains(needle) }
        Page {
            PageHeader(title: "Notes") {
                NavigationLink { NoteEditor(initial: NoteRecord(id: nil, title: "", body: "", updatedAt: "")).modifier(Themed()) } label: {
                    Label("New", systemImage: "plus").font(Typeface.geist(14, .medium))
                }
            }
            Field(placeholder: "Search", text: $search)
            if shown.isEmpty {
                Card { needle.isEmpty ? EmptyNote("No notes yet", "Start one with New.") : EmptyNote("Nothing matches", "Try another word.") }
            } else {
                Card(padding: 4) {
                    ForEach(shown) { note in
                        NavigationLink { NoteEditor(initial: note).modifier(Themed()) } label: {
                            Row {
                                VStack(alignment: .leading) {
                                    Text(note.title.isEmpty ? "Untitled" : note.title).font(Typeface.label).foregroundStyle(palette.ink)
                                    Text(note.body.split(separator: "\n").first.map(String.init) ?? "No text yet")
                                        .font(Typeface.caption).foregroundStyle(palette.inkSoft).lineLimit(1)
                                }
                                Spacer()
                                Text(Format.shortDay(Format.date(moment: note.updatedAt))).font(Typeface.caption).foregroundStyle(palette.inkSoft)
                            }
                        }
                        .buttonStyle(.plain)
                    }
                }
            }
        }
    }
}

/// One note, saved as you type and when you leave.
struct NoteEditor: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @Environment(\.dismiss) private var dismiss
    @State private var id: Int64?
    @State private var title: String
    @State private var text: String
    @State private var preview = false
    @State private var confirmDelete = false
    @State private var dirty = false

    init(initial: NoteRecord) {
        _id = State(initialValue: initial.id)
        _title = State(initialValue: initial.title)
        _text = State(initialValue: initial.body)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            TextField("Title", text: $title).font(Typeface.geist(24, .semibold))
            Divider()
            if preview {
                ScrollView {
                    Text((try? AttributedString(markdown: text, options: .init(interpretedSyntax: .inlineOnlyPreservingWhitespace))) ?? AttributedString(text))
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
            } else {
                TextEditor(text: $text).font(Typeface.geist(16)).scrollContentBackground(.hidden)
            }
        }
        .padding(16)
        .background(palette.background.ignoresSafeArea())
        .toolbar {
            ToolbarItem(placement: .principal) {
                Picker("Mode", selection: $preview) {
                    Text("Write").tag(false)
                    Text("Preview").tag(true)
                }
                .pickerStyle(.segmented)
                .frame(width: 180)
            }
            ToolbarItem(placement: .primaryAction) {
                Button(role: .destructive) { confirmDelete = true } label: { Image(systemName: "trash") }
            }
        }
        .onChange(of: title) { dirty = true }
        .onChange(of: text) { dirty = true }
        .task(id: "\(title)\u{0}\(text)") {
            // Saved once typing has paused.
            try? await Task.sleep(for: .milliseconds(800))
            save()
        }
        .onDisappear(perform: save)
        .alert("Delete \(title.isEmpty ? "Untitled" : title)?", isPresented: $confirmDelete) {
            Button("Delete", role: .destructive) {
                dirty = false
                if let id { store.change { try store.core.deleteNote(id: id) } }
                dismiss()
            }
        } message: { Text("The note is removed for good.") }
    }

    private func save() {
        guard dirty else { return }
        dirty = false
        let note = NoteRecord(id: id, title: title, body: text, updatedAt: "")
        if let saved = try? store.core.saveNote(note: note) { id = saved }
        store.reload()
    }
}

struct SettingsView: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @State private var restoring: BackupRecord?
    @State private var exportFile: DataFile?
    @State private var calendarFile: TextFile?
    @State private var importing = false
    @State private var confirmImport = false

    var body: some View {
        Page {
            PageHeader(title: "Settings")
            SectionTitle("Appearance")
            Card {
                Picker("Theme", selection: Binding(get: { store.theme }, set: { store.setTheme($0) })) {
                    ForEach(ThemeChoice.allCases) { Text($0.label).tag($0) }
                }
                .pickerStyle(.segmented)
            }
            SectionTitle("Notifications").padding(.top, 8)
            Card {
                let prefs = store.reminders
                Stepper(prefs.classMinutes == 0 ? "Before each class: off" : "Before each class: \(prefs.classMinutes) min",
                        value: Binding(get: { Int(prefs.classMinutes) }, set: { var p = prefs; p.classMinutes = Int64($0); store.setReminders(p) }),
                        in: 0...60, step: 5)
                Toggle("Exams and deadlines, a day and an hour before",
                       isOn: Binding(get: { prefs.exams }, set: { var p = prefs; p.exams = $0; store.setReminders(p) }))
                    .padding(.top, 8)
                Toggle("Tasks due today, at 9:00",
                       isOn: Binding(get: { prefs.tasks }, set: { var p = prefs; p.tasks = $0; store.setReminders(p) }))
                    .padding(.top, 8)
            }
            SectionTitle("Your data").padding(.top, 8)
            Card {
                Text("Everything stays on this phone. A backup is made each day and the last seven are kept.")
                    .font(Typeface.caption).foregroundStyle(palette.inkSoft)
                HStack(spacing: 8) {
                    Pill(title: "Back up now", style: .secondary, small: true) {
                        store.change { _ = try store.core.backUpNow() }
                        store.message = "Backed up"
                    }
                    Pill(title: "Export .ics", style: .secondary, small: true) {
                        if let text = try? store.core.calendarIcs() { calendarFile = TextFile(text: text) }
                    }
                }
                .padding(.top, 12)
                ForEach(store.data.backups.prefix(6), id: \.self) { backup in
                    let made = Format.date(moment: backup.made)
                    HStack {
                        Text(backup.daily ? "Daily · \(Format.shortDay(made))" : "By hand · \(Format.shortDay(made)), \(Format.time(made))")
                        Spacer()
                        Pill(title: "Restore", style: .ghost, small: true) { restoring = backup }
                    }
                    .padding(.top, 6)
                }
                Divider().padding(.vertical, 12)
                Text("Move to or from the computer").font(Typeface.label)
                Text("Export makes a file to import on the desktop in Settings. Import replaces what is here with a file from it.")
                    .font(Typeface.caption).foregroundStyle(palette.inkSoft)
                HStack(spacing: 8) {
                    Pill(title: "Export data", small: true) {
                        let url = FileManager.default.temporaryDirectory.appendingPathComponent("export.sqlite")
                        try? FileManager.default.removeItem(at: url)
                        if (try? store.core.exportTo(path: url.path)) != nil, let data = try? Data(contentsOf: url) {
                            exportFile = DataFile(data: data)
                        }
                    }
                    Pill(title: "Import data", style: .secondary, small: true) { confirmImport = true }
                }
                .padding(.top, 10)
            }
            Text("Studydesk \(Bundle.main.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String ?? "")")
                .font(Typeface.caption).foregroundStyle(palette.inkSoft)
        }
        .alert("Restore this backup?", isPresented: Binding(get: { restoring != nil }, set: { if !$0 { restoring = nil } }), presenting: restoring) { backup in
            Button("Restore", role: .destructive) {
                if store.change(rescheduleReminders: true, { try store.core.importFrom(path: backup.path) }) == nil {
                    store.message = "Restored. What was here before is backed up too."
                }
            }
        } message: { _ in Text("Everything is replaced with the backup. What is here now is backed up first.") }
        .alert("Import data?", isPresented: $confirmImport) {
            Button("Choose file", role: .destructive) { importing = true }
        } message: { Text("Everything here is replaced with the file you pick. What is here now is backed up first.") }
        .fileImporter(isPresented: $importing, allowedContentTypes: [.data]) { result in
            guard case let .success(url) = result else { return }
            let access = url.startAccessingSecurityScopedResource()
            defer { if access { url.stopAccessingSecurityScopedResource() } }
            let copy = FileManager.default.temporaryDirectory.appendingPathComponent("import.sqlite")
            try? FileManager.default.removeItem(at: copy)
            do {
                try FileManager.default.copyItem(at: url, to: copy)
                if store.change(rescheduleReminders: true, { try store.core.importFrom(path: copy.path) }) == nil {
                    store.message = "Imported. What was here before is backed up too."
                }
            } catch {
                store.message = "Could not open that file"
            }
        }
        .fileExporter(isPresented: Binding(get: { exportFile != nil }, set: { if !$0 { exportFile = nil } }),
                      document: exportFile, contentType: .data,
                      defaultFilename: "studydesk-\(Format.day(.now)).sqlite") { _ in }
        .fileExporter(isPresented: Binding(get: { calendarFile != nil }, set: { if !$0 { calendarFile = nil } }),
                      document: calendarFile, contentType: .calendarEvent, defaultFilename: "studydesk.ics") { _ in }
    }
}

/// Text to save through the system's file picker.
struct TextFile: FileDocument {
    static var readableContentTypes: [UTType] { [.plainText, .commaSeparatedText, .calendarEvent] }
    var text: String

    init(text: String) { self.text = text }
    init(configuration: ReadConfiguration) throws {
        text = String(decoding: configuration.file.regularFileContents ?? Data(), as: UTF8.self)
    }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper {
        FileWrapper(regularFileWithContents: Data(text.utf8))
    }
}

/// Bytes to save through the system's file picker.
struct DataFile: FileDocument {
    static var readableContentTypes: [UTType] { [.data] }
    var data: Data

    init(data: Data) { self.data = data }
    init(configuration: ReadConfiguration) throws { data = configuration.file.regularFileContents ?? Data() }
    func fileWrapper(configuration: WriteConfiguration) throws -> FileWrapper { FileWrapper(regularFileWithContents: data) }
}
