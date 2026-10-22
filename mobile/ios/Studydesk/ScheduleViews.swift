import SwiftUI

private let weekdays = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"]

struct ScheduleView: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @State private var selected = Date.now
    @State private var editingClass: ClassRecord?
    @State private var editingExam: OneOffRecord?
    @State private var deleting: DeleteRequest?
    @State private var showPast = false

    private struct DeleteRequest: Identifiable {
        let id = UUID()
        let title: String
        let what: String
        let perform: () -> Void
    }

    var body: some View {
        let data = store.data
        Page {
            PageHeader(title: "Schedule", subtitle: "Classes repeat every week.") {
                Pill(title: "Class", style: .secondary, small: true, systemImage: "plus") { editingClass = blankClass(selected) }
                Pill(title: "Exam", small: true, systemImage: "plus") { editingExam = blankExam(selected) }
            }
            WeekStrip(selected: $selected)
            DayAgenda(day: selected)

            SectionTitle("Classes").padding(.top, 8)
            if data.classes.isEmpty {
                Card { EmptyNote("No classes yet", "Add the classes you go to each week.") }
            } else {
                Card(padding: 4) {
                    ForEach(data.classes, id: \.self) { record in
                        Row {
                            Circle().fill(Color(hexString: record.colour)).frame(width: 10, height: 10)
                            VStack(alignment: .leading) {
                                Text(record.title)
                                Text("\(weekdays[Int(record.weekday)].prefix(3)) \(record.start)–\(record.end)\(record.room.isEmpty ? "" : " · \(record.room)")")
                                    .font(Typeface.caption).foregroundStyle(palette.inkSoft)
                            }
                            Spacer()
                            Button { deleting = DeleteRequest(title: record.title, what: "class") { if let id = record.id { store.change(rescheduleReminders: true) { try store.core.deleteClass(id: id) } } } } label: {
                                Image(systemName: "trash").foregroundStyle(palette.inkSoft)
                            }
                            .buttonStyle(.plain)
                        }
                        .onTapGesture { editingClass = record }
                    }
                }
            }

            SectionTitle("Exams and deadlines").padding(.top, 8)
            let upcoming = data.oneOffs.filter { !$0.done && Format.date(moment: $0.end) >= data.now }
            let past = data.oneOffs.filter { !upcoming.contains($0) }
            if data.oneOffs.isEmpty {
                Card { EmptyNote("Nothing coming up", "Exams and deadlines show up here.") }
            } else {
                Card(padding: 4) {
                    if upcoming.isEmpty {
                        Row { Text("Nothing coming up.").foregroundStyle(palette.inkSoft) }
                    }
                    ForEach(upcoming + (showPast ? past.reversed() : []), id: \.self) { item in
                        ExamRow(item: item, now: data.now, edit: { editingExam = item }) {
                            deleting = DeleteRequest(title: item.title, what: "exam or deadline") {
                                if let id = item.id { store.change(rescheduleReminders: true) { try store.core.deleteOneOff(id: id) } }
                            }
                        }
                    }
                }
                if !past.isEmpty {
                    Pill(title: showPast ? "Hide past" : "Show past (\(past.count))", style: .ghost, small: true) { showPast.toggle() }
                }
            }
        }
        .toolbar(.hidden, for: .navigationBar)
        .sheet(item: $editingClass) { record in ClassSheet(initial: record) }
        .sheet(item: $editingExam) { record in ExamSheet(initial: record) }
        .alert(item: $deleting) { request in
            Alert(
                title: Text("Delete \(request.title)?"),
                message: Text("The \(request.what) is removed for good."),
                primaryButton: .destructive(Text("Delete"), action: request.perform),
                secondaryButton: .cancel()
            )
        }
    }

    private func blankClass(_ day: Date) -> ClassRecord {
        let weekday = (Format.calendar.component(.weekday, from: day) + 5) % 7
        return ClassRecord(id: nil, title: "", weekday: UInt8(weekday), start: "09:00", end: "10:00", room: "", colour: classColours[0])
    }

    private func blankExam(_ day: Date) -> OneOffRecord {
        let date = Format.day(day)
        return OneOffRecord(id: nil, title: "", start: "\(date)T09:00", end: "\(date)T10:00", done: false)
    }
}

// The records' own `id` (nil while new) identifies them for sheets and lists.
extension ClassRecord: Identifiable {}

extension OneOffRecord: Identifiable {}
extension TaskRecord: Identifiable {}
extension NoteRecord: Identifiable {}
extension EntryRecord: Identifiable {}

/// The week's days to pick from, with arrows to the weeks around it.
private struct WeekStrip: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @Binding var selected: Date

    var body: some View {
        let monday = store.data.weekStart
        let today = Date.now
        Card(padding: 12) {
            HStack {
                Text(Format.month(monday)).font(Typeface.section)
                Spacer()
                if Format.daysBetween(Store.monday(of: today), monday) != 0 {
                    Pill(title: "Today", style: .ghost, small: true) {
                        store.showWeek(Store.monday(of: today))
                        selected = today
                    }
                }
                Button { move(-7) } label: { Image(systemName: "chevron.left").frame(width: 36, height: 36) }
                Button { move(7) } label: { Image(systemName: "chevron.right").frame(width: 36, height: 36) }
            }
            .foregroundStyle(palette.inkSoft)
            HStack {
                ForEach(0..<7, id: \.self) { offset in
                    let day = Format.calendar.date(byAdding: .day, value: offset, to: monday) ?? monday
                    let chosen = Format.daysBetween(day, selected) == 0
                    let isToday = Format.daysBetween(day, today) == 0
                    let busy = store.data.week.contains { Format.daysBetween(day, Format.date(moment: $0.start)) == 0 }
                    VStack(spacing: 4) {
                        Text(String(weekdays[offset].prefix(1))).font(Typeface.caption).foregroundStyle(palette.inkSoft)
                        Text("\(Format.calendar.component(.day, from: day))")
                            .font(Typeface.label)
                            .foregroundStyle(chosen ? palette.background : isToday ? palette.accentDeep : palette.ink)
                            .frame(width: 34, height: 34)
                            .background(chosen ? palette.ink : isToday ? palette.accentSoft : .clear, in: Circle())
                        Circle().fill(busy ? palette.inkSoft : .clear).frame(width: 4, height: 4)
                    }
                    .frame(maxWidth: .infinity)
                    .contentShape(Rectangle())
                    .onTapGesture { selected = day }
                }
            }
            .padding(.top, 6)
        }
    }

    private func move(_ days: Int) {
        let calendar = Format.calendar
        store.showWeek(calendar.date(byAdding: .day, value: days, to: store.data.weekStart) ?? store.data.weekStart)
        selected = calendar.date(byAdding: .day, value: days, to: selected) ?? selected
    }
}

/// What is on the chosen day, in time order.
private struct DayAgenda: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    let day: Date

    var body: some View {
        let blocks = store.data.week.filter { Format.daysBetween(day, Format.date(moment: $0.start)) == 0 }
        let tasksDue = store.data.tasks.filter { !$0.done && $0.due == Format.day(day) }.count
        let near = abs(Format.daysBetween(.now, day)) <= 1
        Card {
            SectionTitle(near ? "\(Format.relativeDay(day)) · \(Format.shortDay(day))" : Format.longDay(day))
            if blocks.isEmpty && tasksDue == 0 {
                Text("Nothing on this day.").foregroundStyle(palette.inkSoft)
            }
            ForEach(blocks, id: \.self) { block in
                HStack(spacing: 10) {
                    Rectangle().fill(colour(of: block)).frame(width: 4)
                    VStack(alignment: .leading, spacing: 2) {
                        Text(block.title).font(Typeface.label)
                        Text("\(Format.time(Format.date(moment: block.start)))–\(Format.time(Format.date(moment: block.end)))\(block.room.isEmpty ? "" : " · \(block.room)")")
                            .font(Typeface.caption)
                            .foregroundStyle(palette.inkSoft)
                    }
                    .padding(.vertical, 8)
                    Spacer()
                }
                .background(colour(of: block).opacity(palette.dark ? 0.24 : 0.13))
                .clipShape(RoundedRectangle(cornerRadius: 8))
                .padding(.vertical, 3)
            }
            if tasksDue > 0 {
                Text(tasksDue == 1 ? "1 task due" : "\(tasksDue) tasks due")
                    .font(Typeface.caption)
                    .foregroundStyle(palette.accentDeep)
                    .padding(.horizontal, 8)
                    .padding(.vertical, 3)
                    .background(palette.accentSoft, in: RoundedRectangle(cornerRadius: 8))
                    .padding(.top, 6)
            }
        }
    }
}

private struct ExamRow: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    let item: OneOffRecord
    let now: Date
    let edit: () -> Void
    let delete: () -> Void

    var body: some View {
        let start = Format.date(moment: item.start)
        Row {
            RoundCheck(checked: item.done) { done in
                var changed = item
                changed.done = done
                store.change(rescheduleReminders: true) { _ = try store.core.saveOneOff(item: changed) }
            }
            VStack(alignment: .leading) {
                Text(item.title).strikethrough(item.done).foregroundStyle(item.done ? palette.inkSoft : palette.ink)
                Text("\(Format.relativeDay(start, from: now)) · \(Format.shortDay(start)) \(Format.time(start))–\(Format.time(Format.date(moment: item.end)))")
                    .font(Typeface.caption)
                    .foregroundStyle(palette.inkSoft)
            }
            Spacer()
            Button(action: delete) { Image(systemName: "trash").foregroundStyle(palette.inkSoft) }.buttonStyle(.plain)
        }
        .onTapGesture(perform: edit)
    }
}

/// A form in a sheet with Cancel and Save in its bar.
struct FormSheet<Content: View>: View {
    @Environment(\.dismiss) private var dismiss
    let title: String
    var saveLabel = "Save"
    @Binding var error: String?
    let save: () -> Bool
    @ViewBuilder var content: () -> Content

    var body: some View {
        NavigationStack {
            Form {
                content()
                if let error {
                    Text(error).foregroundStyle(.red).font(Typeface.caption)
                }
            }
            .navigationTitle(title)
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button(saveLabel) { if save() { dismiss() } }.bold()
                }
            }
        }
        .modifier(Themed())
        .presentationDetents([.medium, .large])
    }
}

private struct ClassSheet: View {
    @EnvironmentObject private var store: Store
    @State private var record: ClassRecord
    @State private var start: Date
    @State private var end: Date
    @State private var error: String?

    init(initial: ClassRecord) {
        _record = State(initialValue: initial)
        _start = State(initialValue: Format.date(moment: "2000-01-01T\(initial.start)"))
        _end = State(initialValue: Format.date(moment: "2000-01-01T\(initial.end)"))
    }

    var body: some View {
        FormSheet(title: record.id == nil ? "New class" : "Edit class", error: $error, save: save) {
            TextField("Algebra II", text: $record.title)
            Picker("Day", selection: $record.weekday) {
                ForEach(0..<7, id: \.self) { index in Text(weekdays[index]).tag(UInt8(index)) }
            }
            DatePicker("From", selection: $start, displayedComponents: .hourAndMinute)
            DatePicker("To", selection: $end, displayedComponents: .hourAndMinute)
            TextField("Room (optional)", text: $record.room)
            HStack(spacing: 14) {
                ForEach(classColours, id: \.self) { hex in
                    Circle()
                        .fill(Color(hexString: hex))
                        .frame(width: 26, height: 26)
                        .overlay(Circle().stroke(Color.primary, lineWidth: record.colour.caseInsensitiveCompare(hex) == .orderedSame ? 2 : 0).padding(-4))
                        .onTapGesture { record.colour = hex }
                }
            }
            .padding(.vertical, 6)
        }
    }

    private func save() -> Bool {
        var saved = record
        saved.start = Format.time(start)
        saved.end = Format.time(end)
        error = store.change(rescheduleReminders: true) { _ = try store.core.saveClass(class: saved) }
        return error == nil
    }
}

private struct ExamSheet: View {
    @EnvironmentObject private var store: Store
    @State private var title: String
    @State private var start: Date
    @State private var end: Date
    @State private var error: String?
    let initial: OneOffRecord

    init(initial: OneOffRecord) {
        self.initial = initial
        _title = State(initialValue: initial.title)
        _start = State(initialValue: Format.date(moment: initial.start))
        _end = State(initialValue: Format.date(moment: initial.end))
    }

    var body: some View {
        FormSheet(title: initial.id == nil ? "New exam or deadline" : "Edit exam or deadline", saveLabel: initial.id == nil ? "Add" : "Save", error: $error, save: save) {
            TextField("Chemistry exam", text: $title)
            DatePicker("Starts", selection: $start)
                .onChange(of: start) { old, new in
                    // The end moves along, keeping the length.
                    end = end.addingTimeInterval(new.timeIntervalSince(old))
                }
            DatePicker("Ends", selection: $end)
        }
    }

    private func save() -> Bool {
        let record = OneOffRecord(id: initial.id, title: title, start: Format.moment(start), end: Format.moment(end), done: initial.done)
        error = store.change(rescheduleReminders: true) { _ = try store.core.saveOneOff(item: record) }
        return error == nil
    }
}

struct TasksView: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @State private var draft = ""
    @State private var subject = ""
    @State private var due = 0
    @State private var picked = Date.now.addingTimeInterval(2 * 24 * 3600)
    @State private var filter: String?
    @State private var showDone = false
    @State private var editing: TaskRecord?

    private let titles: [TaskGroup: String] = [.overdue: "Overdue", .today: "Today", .upcoming: "Upcoming", .noDate: "No date", .done: "Done"]

    var body: some View {
        let data = store.data
        Page {
            PageHeader(title: "Tasks", subtitle: data.openTasks == 0 ? "Nothing to do." : data.openTasks == 1 ? "1 open task" : "\(data.openTasks) open tasks")
            Card {
                HStack(spacing: 8) {
                    Field(placeholder: "Add a task", text: $draft, onSubmit: add)
                    Pill(title: "Add", action: add)
                }
                Picker("Due", selection: $due) {
                    Text("No date").tag(0)
                    Text("Today").tag(1)
                    Text("Tomorrow").tag(2)
                    Text("Pick").tag(3)
                }
                .pickerStyle(.segmented)
                .padding(.top, 10)
                if due == 3 {
                    DatePicker("Due", selection: $picked, displayedComponents: .date).padding(.top, 6)
                }
                SubjectMenu(subject: $subject).padding(.top, 8)
            }
            let subjects = Array(NSOrderedSet(array: data.tasks.filter { $0.group != .done && !$0.subject.isEmpty }.map(\.subject))) as? [String] ?? []
            if !subjects.isEmpty {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 4) {
                        Chip(title: "All", selected: filter == nil) { filter = nil }
                        ForEach(subjects, id: \.self) { name in Chip(title: name, selected: filter == name) { filter = name } }
                    }
                }
            }
            let shown = data.tasks.filter { filter == nil || $0.subject == filter }
            if shown.isEmpty {
                Card { EmptyNote("No tasks", "Type one above and press Add.") }
            }
            ForEach([TaskGroup.overdue, .today, .upcoming, .noDate, .done], id: \.self) { group in
                let inGroup = shown.filter { $0.group == group }
                if !inGroup.isEmpty {
                    if group == .done {
                        Pill(title: showDone ? "Hide done" : "Show done (\(inGroup.count))", style: .ghost, small: true) { showDone.toggle() }
                    }
                    if group != .done || showDone {
                        HStack {
                            Text(titles[group] ?? "").font(Typeface.section)
                                .foregroundStyle(group == .overdue ? palette.danger : group == .done ? palette.inkSoft : palette.ink)
                            Text("\(inGroup.count)").font(Typeface.caption).foregroundStyle(palette.inkSoft)
                        }
                        Card(padding: 4) {
                            ForEach(inGroup) { task in TaskRow(task: task).onTapGesture { editing = task } }
                        }
                    }
                }
            }
        }
        .toolbar(.hidden, for: .navigationBar)
        .sheet(item: $editing) { task in EditTaskSheet(initial: task) }
    }

    private func add() {
        let title = draft.trimmingCharacters(in: .whitespaces)
        guard !title.isEmpty else { return }
        let calendar = Format.calendar
        let day: Date? = switch due {
        case 1: .now
        case 2: calendar.date(byAdding: .day, value: 1, to: .now)
        case 3: picked
        default: nil
        }
        let task = TaskRecord(id: nil, title: title, subject: subject, due: day.map(Format.day), done: false, group: .noDate)
        if store.change(rescheduleReminders: true, { _ = try store.core.saveTask(task: task) }) == nil {
            draft = ""
        }
    }
}

private struct TaskRow: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    let task: TaskRecord

    var body: some View {
        Row {
            RoundCheck(checked: task.done) { done in
                if let id = task.id { store.change(rescheduleReminders: true) { try store.core.setTaskDone(id: id, done: done) } }
            }
            VStack(alignment: .leading) {
                Text(task.title).strikethrough(task.done).foregroundStyle(task.done ? palette.inkSoft : palette.ink)
                let meta = [task.subject.isEmpty ? nil : task.subject, task.due.map { Format.relativeDay(Format.date(day: $0)) }].compactMap { $0 }
                if !meta.isEmpty {
                    Text(meta.joined(separator: " · "))
                        .font(Typeface.caption)
                        .foregroundStyle(task.group == .overdue ? palette.danger : palette.inkSoft)
                }
            }
            Spacer()
            Button {
                if let id = task.id { store.change(rescheduleReminders: true) { try store.core.deleteTask(id: id) } }
            } label: { Image(systemName: "trash").foregroundStyle(palette.inkSoft) }
            .buttonStyle(.plain)
        }
    }
}

/// A menu of known subjects, with "None" first.
struct SubjectMenu: View {
    @EnvironmentObject private var store: Store
    @Environment(\.palette) private var palette
    @Binding var subject: String

    var body: some View {
        Menu {
            Button("None") { subject = "" }
            ForEach(store.data.subjects, id: \.self) { name in Button(name) { subject = name } }
        } label: {
            HStack {
                Text("Subject").font(Typeface.caption).foregroundStyle(palette.inkSoft)
                Spacer()
                Text(subject.isEmpty ? "None" : subject).foregroundStyle(palette.ink)
                Image(systemName: "chevron.up.chevron.down").font(.system(size: 12)).foregroundStyle(palette.inkSoft)
            }
            .padding(.horizontal, 12)
            .frame(height: 44)
            .background(palette.field, in: RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).stroke(palette.outline))
        }
    }
}

private struct EditTaskSheet: View {
    @EnvironmentObject private var store: Store
    @State private var task: TaskRecord
    @State private var hasDue: Bool
    @State private var due: Date
    @State private var error: String?

    init(initial: TaskRecord) {
        _task = State(initialValue: initial)
        _hasDue = State(initialValue: initial.due != nil)
        _due = State(initialValue: initial.due.map(Format.date(day:)) ?? .now)
    }

    var body: some View {
        FormSheet(title: "Edit task", error: $error, save: save) {
            TextField("Task", text: $task.title)
            Picker("Subject", selection: $task.subject) {
                Text("None").tag("")
                ForEach(store.data.subjects, id: \.self) { Text($0).tag($0) }
            }
            Toggle("Due date", isOn: $hasDue)
            if hasDue { DatePicker("Due", selection: $due, displayedComponents: .date) }
        }
    }

    private func save() -> Bool {
        var saved = task
        saved.due = hasDue ? Format.day(due) : nil
        error = store.change(rescheduleReminders: true) { _ = try store.core.saveTask(task: saved) }
        return error == nil
    }
}
