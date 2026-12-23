// Renders the Homer menu-bar glyph (four waveform bars and a caret) as a black
// template image on a transparent background. Matches the native app icon.
import AppKit

let outDir = CommandLine.arguments.dropFirst().first ?? "src-tauri/icons"
let size = 64
let rep = NSBitmapImageRep(
    bitmapDataPlanes: nil,
    pixelsWide: size,
    pixelsHigh: size,
    bitsPerSample: 8,
    samplesPerPixel: 4,
    hasAlpha: true,
    isPlanar: false,
    colorSpaceName: .deviceRGB,
    bytesPerRow: 0,
    bitsPerPixel: 0
)!

NSGraphicsContext.saveGraphicsState()
NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
NSColor.clear.setFill()
NSRect(x: 0, y: 0, width: size, height: size).fill()

// The native glyph is 21×18 points. Scale it 3× and center it in 64×64.
let scale: CGFloat = 3
let offsetX = (CGFloat(size) - 21 * scale) / 2
let offsetY = (CGFloat(size) - 18 * scale) / 2
NSColor.black.setFill()

let barWidth: CGFloat = 1.6 * scale
let barCenters: [CGFloat] = [2.1, 5.5, 8.9, 12.3]
let barHeights: [CGFloat] = [5.4, 8.8, 12.8, 7.8]
let midY: CGFloat = 9 * scale
for (center, height) in zip(barCenters, barHeights) {
    let x = offsetX + center * scale
    let h = height * scale
    let rect = NSRect(x: x - barWidth / 2, y: offsetY + midY - h / 2, width: barWidth, height: h)
    NSBezierPath(roundedRect: rect, xRadius: barWidth / 2, yRadius: barWidth / 2).fill()
}

let stemWidth: CGFloat = 1.6 * scale
let stemX = offsetX + 17.1 * scale
let caretHeight: CGFloat = 12.8 * scale
NSBezierPath(
    roundedRect: NSRect(
        x: stemX - stemWidth / 2,
        y: offsetY + midY - caretHeight / 2,
        width: stemWidth,
        height: caretHeight
    ),
    xRadius: 0.5 * scale,
    yRadius: 0.5 * scale
).fill()

let capWidth: CGFloat = 4.8 * scale
let capHeight: CGFloat = 1.5 * scale
for capY in [midY + caretHeight / 2 - capHeight, midY - caretHeight / 2] {
    NSBezierPath(
        roundedRect: NSRect(
            x: stemX - capWidth / 2,
            y: offsetY + capY,
            width: capWidth,
            height: capHeight
        ),
        xRadius: 0.8 * scale,
        yRadius: 0.8 * scale
    ).fill()
}

NSGraphicsContext.restoreGraphicsState()

let png = rep.representation(using: .png, properties: [:])!
let url = URL(fileURLWithPath: outDir).appendingPathComponent("tray.png")
try png.write(to: url)
print("Wrote \(url.path)")
