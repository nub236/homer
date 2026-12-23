// Renders Apple's built-in SF Symbol microphone as a black glyph on a
// transparent background. Used for the app icon and the menu-bar icon.
// Usage: swift scripts/render-sf-symbol.swift <output-directory>

import AppKit
import Foundation

enum RenderError: Error, CustomStringConvertible {
    case missingSymbol(String)
    case bitmapFailed
    case pngFailed

    var description: String {
        switch self {
        case .missingSymbol(let name): return "SF Symbol '\(name)' is not available on this macOS version."
        case .bitmapFailed: return "Could not create the bitmap for the icon."
        case .pngFailed: return "Could not encode the icon as PNG."
        }
    }
}

func renderSymbol(symbolName: String, pixelSize: Int, glyphFraction: CGFloat, to url: URL) throws {
    guard let base = NSImage(systemSymbolName: symbolName, accessibilityDescription: "Homer") else {
        throw RenderError.missingSymbol(symbolName)
    }

    // Palette configuration forces the glyph to black regardless of the
    // current system appearance. The background stays transparent.
    let sizeConfig = NSImage.SymbolConfiguration(pointSize: 600, weight: .regular)
    let colorConfig = NSImage.SymbolConfiguration(paletteColors: [NSColor.black])
    guard let symbol = base.withSymbolConfiguration(sizeConfig.applying(colorConfig)) else {
        throw RenderError.missingSymbol(symbolName)
    }

    guard let rep = NSBitmapImageRep(
        bitmapDataPlanes: nil,
        pixelsWide: pixelSize,
        pixelsHigh: pixelSize,
        bitsPerSample: 8,
        samplesPerPixel: 4,
        hasAlpha: true,
        isPlanar: false,
        colorSpaceName: .deviceRGB,
        bytesPerRow: 0,
        bitsPerPixel: 0
    ) else {
        throw RenderError.bitmapFailed
    }
    rep.size = NSSize(width: pixelSize, height: pixelSize)

    guard let context = NSGraphicsContext(bitmapImageRep: rep) else {
        throw RenderError.bitmapFailed
    }

    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = context
    context.imageInterpolation = .high

    NSColor.clear.setFill()
    NSRect(x: 0, y: 0, width: pixelSize, height: pixelSize).fill()

    let source = symbol.size
    let box = CGFloat(pixelSize) * glyphFraction
    let scale = min(box / source.width, box / source.height)
    let width = source.width * scale
    let height = source.height * scale
    let rect = NSRect(
        x: (CGFloat(pixelSize) - width) / 2,
        y: (CGFloat(pixelSize) - height) / 2,
        width: width,
        height: height
    )
    symbol.draw(in: rect, from: .zero, operation: .sourceOver, fraction: 1.0)
    NSGraphicsContext.restoreGraphicsState()

    guard let data = rep.representation(using: .png, properties: [:]) else {
        throw RenderError.pngFailed
    }
    try data.write(to: url)
    print("Rendered \(symbolName) to \(url.path)")
}

let arguments = CommandLine.arguments
guard arguments.count >= 2 else {
    fputs("Usage: swift scripts/render-sf-symbol.swift <output-directory>\n", stderr)
    exit(2)
}
let outputDirectory = URL(fileURLWithPath: arguments[1], isDirectory: true)
try FileManager.default.createDirectory(at: outputDirectory, withIntermediateDirectories: true)

do {
    // App icon: large black microphone in the middle of a transparent square.
    try renderSymbol(
        symbolName: "mic.fill",
        pixelSize: 1024,
        glyphFraction: 0.76,
        to: outputDirectory.appendingPathComponent("source.png")
    )
    // Menu-bar icon: the same SF Symbol, compact for a template image.
    try renderSymbol(
        symbolName: "mic.fill",
        pixelSize: 64,
        glyphFraction: 0.84,
        to: outputDirectory.appendingPathComponent("tray.png")
    )
} catch {
    fputs("Icon rendering failed: \(error)\n", stderr)
    exit(1)
}
