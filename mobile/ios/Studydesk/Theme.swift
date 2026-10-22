import SwiftUI

/// The colours of one theme, the same as the desktop's Studydesk light and
/// dark: Vercel's greys and Apple's blue.
struct Palette {
    let dark: Bool
    let background: Color
    let surface: Color
    let card: Color
    let field: Color
    let outline: Color
    let accent: Color
    let accentSoft: Color
    let accentDeep: Color
    let ink: Color
    let inkSoft: Color
    let free: Color
    let danger: Color

    /// A faint wash of the text colour, for tracks and quiet fills.
    var wash: Color { ink.opacity(0.06) }

    static let light = Palette(
        dark: false,
        background: Color(hex: 0xFAFAFA), surface: .white, card: .white, field: .white,
        outline: Color(hex: 0xEAEAEA), accent: Color(hex: 0x0071E3), accentSoft: Color(hex: 0xE8F1FD),
        accentDeep: Color(hex: 0x0058B0), ink: Color(hex: 0x171717), inkSoft: Color(hex: 0x666666),
        free: Color(hex: 0x1F9D55), danger: Color(hex: 0xE5484D)
    )

    static let dark = Palette(
        dark: true,
        background: .black, surface: Color(hex: 0x0A0A0A), card: Color(hex: 0x0A0A0A), field: Color(hex: 0x111111),
        outline: Color(hex: 0x262626), accent: Color(hex: 0x0A84FF), accentSoft: Color(hex: 0x0B2140),
        accentDeep: Color(hex: 0x52A8FF), ink: Color(hex: 0xEDEDED), inkSoft: Color(hex: 0xA1A1A1),
        free: Color(hex: 0x30D158), danger: Color(hex: 0xFF6369)
    )
}

extension Color {
    init(hex: UInt32) {
        self.init(
            red: Double((hex >> 16) & 0xFF) / 255,
            green: Double((hex >> 8) & 0xFF) / 255,
            blue: Double(hex & 0xFF) / 255
        )
    }

    /// `#rrggbb`, with grey for anything else.
    init(hexString: String) {
        let digits = hexString.trimmingCharacters(in: CharacterSet(charactersIn: "#"))
        if digits.count == 6, let value = UInt32(digits, radix: 16) {
            self.init(hex: value)
        } else {
            self = .gray
        }
    }
}

/// Colours for classes, the same as the desktop's swatches.
let classColours = ["#0A84FF", "#30B158", "#FF9F0A", "#BF5AF2", "#FF375F", "#40C8E0"]
/// The red exams and deadlines are drawn in.
let examColour = Color(hex: 0xFF453A)

/// Which theme the person chose in Settings.
enum ThemeChoice: String, CaseIterable, Identifiable {
    case system, light, dark
    var id: String { rawValue }
    var label: String {
        switch self {
        case .system: "Match system"
        case .light: "Light"
        case .dark: "Dark"
        }
    }
    var scheme: ColorScheme? {
        switch self {
        case .system: nil
        case .light: .light
        case .dark: .dark
        }
    }
}

private struct PaletteKey: EnvironmentKey {
    static let defaultValue = Palette.light
}

extension EnvironmentValues {
    var palette: Palette {
        get { self[PaletteKey.self] }
        set { self[PaletteKey.self] = newValue }
    }
}

/// Geist, Vercel's interface face, and Geist Mono for figures that count.
enum Typeface {
    static func geist(_ size: CGFloat, _ weight: Font.Weight = .regular) -> Font {
        .custom("Geist", size: size).weight(weight)
    }

    static func mono(_ size: CGFloat) -> Font { .custom("Geist Mono", size: size) }

    static let pageTitle = geist(30, .semibold)
    static let title = geist(20, .semibold)
    static let section = geist(15, .semibold)
    static let body = geist(16)
    static let label = geist(15, .medium)
    static let caption = geist(13)
    static let figure = geist(26, .semibold)
}

/// Picks the palette from the colour scheme in use.
struct Themed: ViewModifier {
    @Environment(\.colorScheme) private var scheme

    func body(content: Content) -> some View {
        let palette = scheme == .dark ? Palette.dark : Palette.light
        content
            .environment(\.palette, palette)
            .tint(palette.accent)
            .font(Typeface.body)
            .foregroundStyle(palette.ink)
    }
}
