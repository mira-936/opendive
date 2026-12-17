// Draws opendive's icons: a pointer diving tip first into water, with the rings it makes.
//
//     swift native/icons/make.swift native/icons
//
// It writes the macOS app icon (opendive.icns, through iconutil), the Windows app icon (opendive.ico),
// the menu bar's template image (tray-template.png, tray-template@2x.png) and the Windows tray icon
// (tray.png, tray@2x.png). Each platform has its own: macOS's sits in a rounded square with a margin
// round it, as Apple's grid has it; Windows's fills its square with gentler corners, as Fluent's do,
// and its smallest sizes keep only one ring so they stay sharp.

import AppKit
import CoreGraphics
import Foundation

let out = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : ".")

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

/// Draws the icon at `size` pixels square.
func draw(_ kind: Kind, _ size: Int) -> CGImage {
    let s = CGFloat(size)
    let space = CGColorSpace(name: CGColorSpace.sRGB)!
    let cx = CGContext(
        data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: space,
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
    // Drawn on a grid of 1024, from the top down.
    cx.translateBy(x: 0, y: s)
    cx.scaleBy(x: s / 1024, y: -s / 1024)
    cx.setLineCap(.round)
    let small = size <= 32

    // Where the pointer goes in: the middle of the rings.
    var splash = CGPoint(x: 545, y: 650)
    var plate = CGRect(x: 0, y: 0, width: 1024, height: 1024)
    switch kind {
    case .mac:
        // Apple's grid: an 824 square in the middle of 1024, with room for its shadow.
        plate = CGRect(x: 100, y: 100, width: 824, height: 824)
        let body = CGPath(roundedRect: plate, cornerWidth: 185, cornerHeight: 185, transform: nil)
        cx.saveGState()
        cx.setShadow(offset: CGSize(width: 0, height: -10), blur: 24, color: color(0x000000, 0.32))
        cx.addPath(body)
        cx.setFillColor(color(0x2f5be6))
        cx.fillPath()
        cx.restoreGState()
        fill(cx, body, plate)
    case .windows:
        // Fluent: the square nearly to its edges, with gentle corners.
        let inset: CGFloat = small ? 0 : 32
        plate = CGRect(x: inset, y: inset, width: 1024 - 2 * inset, height: 1024 - 2 * inset)
        let body = CGPath(roundedRect: plate, cornerWidth: small ? 160 : 150, cornerHeight: small ? 160 : 150, transform: nil)
        fill(cx, body, plate)
    case .template:
        splash = CGPoint(x: 600, y: 700)
    }

    // The rings, flattened as water seen from a little above. Fewer, and bolder, when small.
    let ink = kind == .template ? color(0x000000) : color(0xffffff)
    let rings: [(CGFloat, CGFloat, CGFloat)] =
        switch kind {
        case .template: [(380, 1, 64)]
        case _ where size <= 16: [(420, 1, 90)]
        case _ where small: [(400, 1, 64)]
        default: [(230, 0.9, 26), (400, 0.5, 22), (570, 0.22, 18)]
        }
    // The pointer, tip in the water, leaning as it dives: upside down and leaning a little, so it is
    // still a pointer, with its one straight edge, going in tip first.
    let scale: CGFloat = kind == .template ? 26 : (size <= 16 ? 29 : small ? 24 : 21)
    var place = CGAffineTransform(translationX: splash.x, y: splash.y - (kind == .template ? 10 : 18))
        .rotated(by: 165 * .pi / 180)
        .scaledBy(x: scale, y: scale)
    let arrow = pointer().copy(using: &place)!
    // A gap round the pointer keeps it apart from the rings, however small it is drawn.
    let gap: CGFloat = size <= 16 ? 90 : small || kind == .template ? 70 : 36
    let around = arrow.union(arrow.copy(strokingWithWidth: gap, lineCap: .round, lineJoin: .round, miterLimit: 10))

    cx.saveGState()
    cx.addPath(CGPath(rect: CGRect(x: 0, y: 0, width: 1024, height: 1024), transform: nil).subtracting(around))
    cx.clip()
    for (width, alpha, line) in rings {
        let height = width * 0.3
        cx.setStrokeColor(ink.copy(alpha: alpha)!)
        cx.setLineWidth(line)
        cx.strokeEllipse(in: CGRect(x: splash.x - width / 2, y: splash.y - height / 2, width: width, height: height))
    }
    cx.restoreGState()

    cx.saveGState()
    if kind != .template && !small {
        cx.setShadow(offset: CGSize(width: 0, height: -10), blur: 28, color: color(0x0a1a5c, 0.45))
    }
    cx.addPath(arrow)
    cx.setFillColor(ink)
    cx.fillPath()
    cx.restoreGState()

    return cx.makeImage()!
}

/// The plate: deep water, lighter at the top.
func fill(_ cx: CGContext, _ body: CGPath, _ plate: CGRect) {
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    let gradient = CGGradient(
        colorsSpace: CGColorSpace(name: CGColorSpace.sRGB), colors: [color(0x4a86ff), color(0x2f5be6), color(0x1a2f9e)] as CFArray,
        locations: [0, 0.5, 1])!
    cx.drawLinearGradient(gradient, start: CGPoint(x: 0, y: plate.minY), end: CGPoint(x: 0, y: plate.maxY), options: [])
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
