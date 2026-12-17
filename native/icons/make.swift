// Draws opendive's icons: a deep blue pointer diving tip first into a bright sky-blue pool, with the
// rings of light it makes.
//
//     swift native/icons/make.swift native/icons
//
// It writes the macOS app icon (opendive.icns, through iconutil), the Windows app icon (opendive.ico),
// the menu bar's template image (tray-template.png, tray-template@2x.png) and the Windows tray icon
// (tray.png, tray@2x.png). Each platform has its own: macOS's sits in a rounded square with a margin
// round it, as Apple's grid has it; Windows's fills its square with gentler corners, as Fluent's do.
// The smallest sizes keep one ring and no glow, so they stay sharp.

import AppKit
import CoreGraphics
import Foundation

let out = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : ".")
let space = CGColorSpace(name: CGColorSpace.sRGB)!

enum Kind { case mac, windows, template }

/// The pointer, tip at the origin and pointing up and to the left, 20 units long.
func pointer() -> CGPath {
    let path = CGMutablePath()
    let points: [CGPoint] = [
        CGPoint(x: 0, y: 0), CGPoint(x: 0, y: 17.2), CGPoint(x: 4.3, y: 13.3), CGPoint(x: 7.2, y: 19.6),
        CGPoint(x: 10.1, y: 18.3), CGPoint(x: 7.3, y: 12.1), CGPoint(x: 12.9, y: 12.1),
    ]
    path.addLines(between: points)
    path.closeSubpath()
    return path
}

func color(_ hex: UInt32, _ alpha: CGFloat = 1) -> CGColor {
    CGColor(
        srgbRed: CGFloat((hex >> 16) & 0xff) / 255, green: CGFloat((hex >> 8) & 0xff) / 255,
        blue: CGFloat(hex & 0xff) / 255, alpha: alpha)
}

func gradient(_ colors: [CGColor], _ locations: [CGFloat]) -> CGGradient {
    CGGradient(colorsSpace: space, colors: colors as CFArray, locations: locations)!
}

/// Draws the icon at `size` pixels square.
func draw(_ kind: Kind, _ size: Int) -> CGImage {
    let s = CGFloat(size)
    let cx = CGContext(
        data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    // Drawn on a grid of 1024, from the top down.
    cx.translateBy(x: 0, y: s)
    cx.scaleBy(x: s / 1024, y: -s / 1024)
    cx.setLineCap(.round)
    let small = size <= 32
    let rich = kind != .template && !small

    // Where the pointer goes in: the middle of the rings.
    var splash = CGPoint(x: 545, y: 640)
    var body: CGPath?
    switch kind {
    case .mac:
        // Apple's grid: an 824 square in the middle of 1024, with room for its shadow.
        let plate = CGRect(x: 100, y: 100, width: 824, height: 824)
        body = CGPath(roundedRect: plate, cornerWidth: 185, cornerHeight: 185, transform: nil)
    case .windows:
        // Fluent: the square nearly to its edges, with gentler corners.
        let inset: CGFloat = small ? 0 : 32
        let plate = CGRect(x: inset, y: inset, width: 1024 - 2 * inset, height: 1024 - 2 * inset)
        body = CGPath(roundedRect: plate, cornerWidth: small ? 170 : 150, cornerHeight: small ? 170 : 150, transform: nil)
    case .template:
        splash = CGPoint(x: 600, y: 700)
    }
    if let body {
        if kind == .mac {
            cx.saveGState()
            cx.setShadow(offset: CGSize(width: 0, height: -12), blur: 30, color: color(0x0b2a6b, 0.35))
            cx.addPath(body)
            cx.setFillColor(color(0x5b9bf8))
            cx.fillPath()
            cx.restoreGState()
        }
        sky(cx, body, splash, rich)
    }

    // The pointer, leaning as it dives: upside down and turned a little, so it is still a pointer,
    // with its one straight edge, going in tip first. Its corners are rounded where there is room.
    let scale: CGFloat = kind == .template ? 26 : (size <= 16 ? 29 : small ? 24 : 21)
    var place = CGAffineTransform(translationX: splash.x, y: splash.y - (kind == .template ? 10 : 6))
        .rotated(by: 165 * .pi / 180)
        .scaledBy(x: scale, y: scale)
    let sharp = pointer().copy(using: &place)!
    let arrow = rich ? sharp.union(sharp.copy(strokingWithWidth: 26, lineCap: .round, lineJoin: .round, miterLimit: 10)) : sharp

    // The rings, flattened as water seen from a little above. A gap round the pointer keeps it apart
    // from them, however small it is drawn.
    let ink = kind == .template ? color(0x000000) : color(0xffffff)
    let rings: [(CGFloat, CGFloat, CGFloat)] =
        switch kind {
        case .template: [(380, 1, 64)]
        case _ where size <= 16: [(420, 1, 90)]
        case _ where small: [(400, 1, 64)]
        default: [(250, 0.95, 22), (440, 0.6, 16), (630, 0.3, 12)]
        }
    let gap: CGFloat = size <= 16 ? 90 : small || kind == .template ? 70 : 40
    let around = arrow.union(arrow.copy(strokingWithWidth: gap, lineCap: .round, lineJoin: .round, miterLimit: 10))
    cx.saveGState()
    cx.addPath(CGPath(rect: CGRect(x: 0, y: 0, width: 1024, height: 1024), transform: nil).subtracting(around))
    cx.clip()
    if rich {
        cx.setShadow(offset: .zero, blur: 22, color: color(0xffffff, 0.9))
    }
    for (width, alpha, line) in rings {
        let height = width * 0.3
        cx.setStrokeColor(ink.copy(alpha: alpha)!)
        cx.setLineWidth(line)
        cx.strokeEllipse(in: CGRect(x: splash.x - width / 2, y: splash.y - height / 2, width: width, height: height))
    }
    cx.restoreGState()

    cx.saveGState()
    if rich {
        // Deep blue, lit from above, with the glow of the water under it.
        cx.saveGState()
        cx.setShadow(offset: CGSize(width: 0, height: -18), blur: 60, color: color(0x1d3bd8, 0.6))
        cx.addPath(arrow)
        cx.setFillColor(color(0x0d1a52))
        cx.fillPath()
        cx.restoreGState()
        cx.addPath(arrow)
        cx.clip()
        let box = arrow.boundingBox
        cx.drawLinearGradient(
            gradient([color(0x2a3f9c), color(0x101d5e), color(0x070f3a)], [0, 0.55, 1]),
            start: CGPoint(x: box.minX, y: box.minY), end: CGPoint(x: box.maxX, y: box.maxY), options: [])
        // A soft light on its upper edge.
        let lit = CGPoint(x: box.minX + box.width * 0.3, y: box.minY + box.height * 0.2)
        cx.drawRadialGradient(
            gradient([color(0xffffff, 0.28), color(0xffffff, 0)], [0, 1]), startCenter: lit, startRadius: 0, endCenter: lit,
            endRadius: box.width * 0.6, options: [])
    } else {
        cx.addPath(arrow)
        cx.setFillColor(kind == .template ? ink : color(0x0d1a52))
        cx.fillPath()
    }
    cx.restoreGState()

    if let body, rich {
        glass(cx, body)
    }
    return cx.makeImage()!
}

/// A glow of `hex`, strongest at `at` and gone `radius` from it, flattened by `squash`.
func glow(_ cx: CGContext, _ hex: UInt32, _ alpha: CGFloat, at: CGPoint, radius: CGFloat, squash: CGFloat = 1) {
    cx.saveGState()
    cx.translateBy(x: at.x, y: at.y)
    cx.scaleBy(x: 1, y: squash)
    cx.drawRadialGradient(
        gradient([color(hex, alpha), color(hex, 0)], [0, 1]), startCenter: .zero, startRadius: 0, endCenter: .zero, endRadius: radius,
        options: [])
    cx.restoreGState()
}

/// The plate: a bright sky, blue at the top going to cyan, with light in its corners and a pool of
/// light where the pointer goes in.
func sky(_ cx: CGContext, _ body: CGPath, _ splash: CGPoint, _ rich: Bool) {
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    cx.drawLinearGradient(
        gradient([color(0x4c86f5), color(0x5ea6f8), color(0x86d6fb)], [0, 0.5, 1]), start: CGPoint(x: 0, y: 60),
        end: CGPoint(x: 0, y: 980), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    glow(cx, 0x3d6ef2, 0.75, at: CGPoint(x: 330, y: 150), radius: 520)
    glow(cx, 0x7ee6ff, 0.9, at: CGPoint(x: 120, y: 980), radius: 560)
    glow(cx, 0xd8edff, 0.9, at: CGPoint(x: 980, y: 140), radius: 560)
    glow(cx, 0xb5dcff, 0.7, at: CGPoint(x: 1000, y: 780), radius: 420)
    if rich {
        glow(cx, 0xffffff, 0.6, at: splash, radius: 360, squash: 0.42)
        glow(cx, 0x4a5cff, 0.35, at: CGPoint(x: splash.x - 20, y: splash.y + 30), radius: 220, squash: 0.5)
    }
    cx.restoreGState()
}

/// The edge of the plate, as glass catches light: a bright rim, and a sheen across the top.
func glass(_ cx: CGContext, _ body: CGPath) {
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    let box = body.boundingBox
    cx.drawLinearGradient(
        gradient([color(0xffffff, 0.3), color(0xffffff, 0)], [0, 1]), start: CGPoint(x: 0, y: box.minY),
        end: CGPoint(x: 0, y: box.minY + box.height * 0.45), options: [])
    cx.addPath(body)
    cx.setLineWidth(10)
    cx.setStrokeColor(color(0xffffff, 0.45))
    cx.strokePath()
    cx.restoreGState()
}

func png(_ image: CGImage) -> Data {
    NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])!
}

func write(_ data: Data, _ name: String) {
    try! data.write(to: out.appendingPathComponent(name))
}

// macOS: an iconset, made into an icns.
let set = out.appendingPathComponent("opendive.iconset")
try? FileManager.default.removeItem(at: set)
try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for points in [16, 32, 128, 256, 512] {
    for scale in [1, 2] {
        let name = scale == 1 ? "icon_\(points)x\(points).png" : "icon_\(points)x\(points)@2x.png"
        try! png(draw(.mac, points * scale)).write(to: set.appendingPathComponent(name))
    }
}
let iconutil = Process()
iconutil.executableURL = URL(fileURLWithPath: "/usr/bin/iconutil")
iconutil.arguments = ["-c", "icns", set.path, "-o", out.appendingPathComponent("opendive.icns").path]
try! iconutil.run()
iconutil.waitUntilExit()
try? FileManager.default.removeItem(at: set)

// Windows: every size in one ico, each a PNG, as Windows Vista and later read them.
let sizes = [16, 20, 24, 32, 40, 48, 64, 256]
var ico = Data([0, 0, 1, 0, UInt8(sizes.count), 0])
let pictures = sizes.map { png(draw(.windows, $0)) }
var offset = 6 + 16 * sizes.count
for (size, picture) in zip(sizes, pictures) {
    let side = UInt8(size >= 256 ? 0 : size)
    ico.append(contentsOf: [side, side, 0, 0, 1, 0, 32, 0])
    withUnsafeBytes(of: UInt32(picture.count).littleEndian) { ico.append(contentsOf: $0) }
    withUnsafeBytes(of: UInt32(offset).littleEndian) { ico.append(contentsOf: $0) }
    offset += picture.count
}
pictures.forEach { ico.append($0) }
write(ico, "opendive.ico")

// The menu bar's template image, 18 points, and the Windows tray's 16-pixel icon.
write(png(draw(.template, 18)), "tray-template.png")
write(png(draw(.template, 36)), "tray-template@2x.png")
write(png(draw(.windows, 16)), "tray.png")
write(png(draw(.windows, 32)), "tray@2x.png")

// Large ones to look at, when asked for: swift make.swift <folder> preview
if CommandLine.arguments.count > 2 && CommandLine.arguments[2] == "preview" {
    write(png(draw(.mac, 1024)), "preview-mac.png")
    write(png(draw(.windows, 256)), "preview-windows.png")
}
