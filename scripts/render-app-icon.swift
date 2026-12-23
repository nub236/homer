// Draws the 1024x1024 Homer app icon source: a dark rounded square with a
// short white waveform and a bright gold bar that is centered and taller than
// the waveform.
import AppKit
import CoreGraphics
import Foundation

let size = 1024
let colorSpace = CGColorSpaceCreateDeviceRGB()
guard let ctx = CGContext(
    data: nil,
    width: size,
    height: size,
    bitsPerComponent: 8,
    bytesPerRow: 0,
    space: colorSpace,
    bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
) else {
    fatalError("Could not create the icon context.")
}

func color(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat) -> CGColor {
    CGColor(colorSpace: colorSpace, components: [r, g, b, 1])!
}

func fillRounded(_ rect: CGRect, radius: CGFloat, colors: [CGColor], from: CGPoint, to: CGPoint) {
    let path = CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
    ctx.saveGState()
    ctx.addPath(path)
    ctx.clip()
    let gradient = CGGradient(colorsSpace: colorSpace, colors: colors as CFArray, locations: nil)!
    ctx.drawLinearGradient(gradient, start: from, end: to, options: [])
    ctx.restoreGState()
}

func fillSolidRounded(_ rect: CGRect, radius: CGFloat, color fill: CGColor) {
    let path = CGPath(roundedRect: rect, cornerWidth: radius, cornerHeight: radius, transform: nil)
    ctx.saveGState()
    ctx.setFillColor(fill)
    ctx.addPath(path)
    ctx.fillPath()
    ctx.restoreGState()
}

// Dark rounded-square background.
fillRounded(
    CGRect(x: 100, y: 100, width: 824, height: 824),
    radius: 185,
    colors: [color(0.19, 0.19, 0.19), color(0.09, 0.09, 0.09), color(0.015, 0.015, 0.015)],
    from: CGPoint(x: 0, y: 924),
    to: CGPoint(x: 0, y: 100)
)

// Waveform bars, centered on y = 512 and a little shorter than before.
let centerY: CGFloat = 512
let barWidth: CGFloat = 62
let bars: [(CGFloat, CGFloat)] = [
    (248, 170),
    (360, 280),
    (472, 400),
    (584, 250),
]
for (centerX, height) in bars {
    let rect = CGRect(x: centerX - barWidth / 2, y: centerY - height / 2, width: barWidth, height: height)
    fillRounded(
        rect,
        radius: barWidth / 2,
        colors: [color(1.0, 1.0, 1.0), color(0.85, 0.85, 0.85)],
        from: CGPoint(x: 0, y: 712),
        to: CGPoint(x: 0, y: 312)
    )
}

// Amber bar with caps. It is one solid color, centered on the same y = 512,
// and still extends above and below the waveform by the same amount.
let amber = color(0.98, 0.66, 0.04)

// Vertical bar.
fillSolidRounded(
    CGRect(x: 739, y: 280, width: 42, height: 464),
    radius: 21,
    color: amber
)
// Top cap.
fillSolidRounded(
    CGRect(x: 708, y: 252, width: 104, height: 42),
    radius: 21,
    color: amber
)
// Bottom cap.
fillSolidRounded(
    CGRect(x: 708, y: 730, width: 104, height: 42),
    radius: 21,
    color: amber
)

guard let image = ctx.makeImage() else {
    fatalError("Could not make the icon image.")
}
let rep = NSBitmapImageRep(cgImage: image)
guard let png = rep.representation(using: .png, properties: [:]) else {
    fatalError("Could not encode the icon PNG.")
}

let out = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "src-tauri/icons/source.png"
try png.write(to: URL(fileURLWithPath: out))
print("Wrote \(out)")
