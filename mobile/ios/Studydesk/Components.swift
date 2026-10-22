import SwiftUI

/// A page: its title, a line under it, actions on the right.
struct PageHeader<Actions: View>: View {
    @Environment(\.palette) private var palette
    let title: String
    var subtitle = ""
    @ViewBuilder var actions: () -> Actions

    var body: some View {
        HStack(alignment: .center) {
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(Typeface.pageTitle).foregroundStyle(palette.ink)
                if !subtitle.isEmpty {
                    Text(subtitle).font(Typeface.caption).foregroundStyle(palette.inkSoft)
                }
            }
            Spacer()
            HStack(spacing: 8) { actions() }
        }
        .padding(.top, 8)
        .padding(.bottom, 20)
    }
}

extension PageHeader where Actions == EmptyView {
    init(title: String, subtitle: String = "") {
        self.init(title: title, subtitle: subtitle) { EmptyView() }
    }
}

/// A small heading over a group of things, with something on its right.
struct SectionTitle<Trailing: View>: View {
    @Environment(\.palette) private var palette
    let text: String
    @ViewBuilder var trailing: () -> Trailing

    var body: some View {
        HStack {
            Text(text).font(Typeface.section).foregroundStyle(palette.ink)
            Spacer()
            trailing()
        }
        .padding(.bottom, 6)
    }
}

extension SectionTitle where Trailing == EmptyView {
    init(_ text: String) {
        self.init(text: text) { EmptyView() }
    }
}

/// A card: the card colour, a hairline outline, rounded 12.
struct Card<Content: View>: View {
    @Environment(\.palette) private var palette
    var padding: CGFloat = 18
    @ViewBuilder var content: () -> Content

    var body: some View {
        VStack(alignment: .leading, spacing: 0) { content() }
            .padding(padding)
            .frame(maxWidth: .infinity, alignment: .leading)
            .background(palette.card, in: RoundedRectangle(cornerRadius: 12))
            .overlay(RoundedRectangle(cornerRadius: 12).stroke(palette.outline, lineWidth: 1))
    }
}

enum PillStyle { case primary, accent, secondary, ghost, danger }

/// A button in the Vercel manner: ink for the main action, outlined beside it.
struct Pill: View {
    @Environment(\.palette) private var palette
    let title: String
    var style = PillStyle.primary
    var small = false
    var systemImage: String?
    let action: () -> Void

    var body: some View {
        let (fill, ink, border): (Color, Color, Color) = switch style {
        case .primary: (palette.ink, palette.background, .clear)
        case .accent: (palette.accent, .white, .clear)
        case .secondary: (palette.surface, palette.ink, palette.outline)
        case .ghost: (.clear, palette.inkSoft, .clear)
        case .danger: (palette.danger, .white, .clear)
        }
        Button(action: action) {
            HStack(spacing: 6) {
                if let systemImage { Image(systemName: systemImage).font(.system(size: small ? 12 : 14, weight: .semibold)) }
                Text(title).font(Typeface.geist(small ? 14 : 15, .medium)).lineLimit(1)
            }
            .foregroundStyle(ink)
            .padding(.horizontal, small ? 12 : 16)
            .frame(height: small ? 32 : 40)
            .background(fill, in: RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).stroke(border, lineWidth: 1))
        }
        .buttonStyle(.plain)
    }
}

/// A round box to tick off, as in Reminders.
struct RoundCheck: View {
    @Environment(\.palette) private var palette
    let checked: Bool
    let toggle: (Bool) -> Void

    var body: some View {
        Button { toggle(!checked) } label: {
            ZStack {
                Circle().stroke(checked ? palette.accent : palette.inkSoft, lineWidth: 1.5)
                if checked {
                    Circle().fill(palette.accent)
                    Image(systemName: "checkmark").font(.system(size: 11, weight: .bold)).foregroundStyle(.white)
                }
            }
            .frame(width: 22, height: 22)
            .padding(3)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .animation(.easeOut(duration: 0.15), value: checked)
    }
}

/// A thin bar showing a fraction.
struct ProgressLine: View {
    @Environment(\.palette) private var palette
    let fraction: Double
    let tint: Color

    var body: some View {
        GeometryReader { proxy in
            ZStack(alignment: .leading) {
                Capsule().fill(palette.wash)
                Capsule().fill(tint).frame(width: proxy.size.width * min(max(fraction, 0), 1))
            }
        }
        .frame(height: 6)
        .animation(.easeOut(duration: 0.6), value: fraction)
    }
}

/// A ring that fills clockwise from the top.
struct Ring<Label: View>: View {
    @Environment(\.palette) private var palette
    let fraction: Double
    let colour: Color
    let size: CGFloat
    let width: CGFloat
    @ViewBuilder var label: () -> Label

    var body: some View {
        ZStack {
            Circle().stroke(palette.wash, lineWidth: width)
            Circle()
                .trim(from: 0, to: min(max(fraction, 0), 1))
                .stroke(colour, style: StrokeStyle(lineWidth: width, lineCap: .round))
                .rotationEffect(.degrees(-90))
            label()
        }
        .frame(width: size, height: size)
        .animation(.easeOut(duration: 0.7), value: fraction)
    }
}

/// A big number with its caption.
struct Figure: View {
    @Environment(\.palette) private var palette
    let caption: String
    let value: String
    var colour: Color?

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(caption).font(Typeface.caption).foregroundStyle(palette.inkSoft)
            Text(value).font(Typeface.figure).foregroundStyle(colour ?? palette.ink).lineLimit(1).minimumScaleFactor(0.7)
        }
    }
}

/// What a list says when there is nothing in it yet.
struct EmptyNote: View {
    @Environment(\.palette) private var palette
    let title: String
    let body_: String

    init(_ title: String, _ body: String) {
        self.title = title
        self.body_ = body
    }

    var body: some View {
        VStack(spacing: 6) {
            Image(systemName: "plus")
                .font(.system(size: 15, weight: .medium))
                .foregroundStyle(palette.inkSoft)
                .frame(width: 40, height: 40)
                .background(palette.wash, in: RoundedRectangle(cornerRadius: 8))
                .overlay(RoundedRectangle(cornerRadius: 8).stroke(palette.outline))
            Text(title).font(Typeface.section)
            Text(body_).font(Typeface.caption).foregroundStyle(palette.inkSoft)
        }
        .frame(maxWidth: .infinity)
        .padding(.vertical, 24)
    }
}

/// A text field like Geist's: the field colour with a hairline.
struct Field: View {
    @Environment(\.palette) private var palette
    let placeholder: String
    @Binding var text: String
    var onSubmit: () -> Void = {}

    var body: some View {
        TextField(placeholder, text: $text)
            .font(Typeface.body)
            .padding(.horizontal, 12)
            .frame(minHeight: 44)
            .background(palette.field, in: RoundedRectangle(cornerRadius: 8))
            .overlay(RoundedRectangle(cornerRadius: 8).stroke(palette.outline))
            .onSubmit(onSubmit)
    }
}

/// A chip to filter or pick with.
struct Chip: View {
    @Environment(\.palette) private var palette
    let title: String
    let selected: Bool
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            Text(title)
                .font(Typeface.caption)
                .foregroundStyle(selected ? palette.ink : palette.inkSoft)
                .padding(.horizontal, 12)
                .frame(height: 32)
                .background(selected ? palette.surface : .clear, in: RoundedRectangle(cornerRadius: 8))
                .overlay(RoundedRectangle(cornerRadius: 8).stroke(selected ? palette.outline : .clear))
        }
        .buttonStyle(.plain)
    }
}

/// The page's scrolling column, on the page colour.
struct Page<Content: View>: View {
    @Environment(\.palette) private var palette
    @ViewBuilder var content: () -> Content

    var body: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 12) { content() }
                .padding(.horizontal, 16)
                .padding(.bottom, 24)
        }
        .background(palette.background.ignoresSafeArea())
        .scrollDismissesKeyboard(.interactively)
    }
}

/// A list card's row: content with a hairline under all but the last.
struct Row<Content: View>: View {
    @ViewBuilder var content: () -> Content

    var body: some View {
        HStack(spacing: 12) { content() }
            .padding(.horizontal, 14)
            .padding(.vertical, 10)
            .frame(maxWidth: .infinity, minHeight: 52, alignment: .leading)
            .contentShape(Rectangle())
    }
}
