// Draws opendive's icons: a deep blue pointer with sparks at its tip, on a bright sky under glass.
//
//     swift native/icons/make.swift native/icons
//
// It writes the macOS app icon (opendive.icns, through iconutil), the Windows app icon (opendive.ico),
// the menu bar's template image (tray-template.png, tray-template@2x.png) and the Windows tray icon
// (tray.png, tray@2x.png). Each platform has its own: macOS's sits in a rounded square with a margin
// round it, as Apple's grid has it; Windows's fills its square with gentler corners, as Fluent's do.
// The smallest sizes draw the pointer and its sparks larger and plain, so they stay sharp.
//
// The pointer and its sparks are Hugeicons' "cursor magic selection 04", from
// @hugeicons/core-free-icons 4.5.0, under the MIT License:
//
// Copyright (c) 2025 Hugeicons
//
// Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
// associated documentation files (the "Software"), to deal in the Software without restriction,
// including without limitation the rights to use, copy, modify, merge, publish, distribute,
// sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in all copies or
// substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
// NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
// NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
// DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT
// OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.

import AppKit
import CoreGraphics
import Foundation

let out = URL(fileURLWithPath: CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : ".")
let space = CGColorSpace(name: CGColorSpace.sRGB)!

enum Kind { case mac, windows, template }

/// The pointer and the rays at its tip, on Hugeicons' grid of 24: see the notice at the top.
let cursor = "M12.669 8.35811L17.6969 10.3256C20.5969 11.4604 22.0469 12.0277 21.9988 12.9278C21.9508 13.8278 20.4375 14.2405 17.4111 15.0659C16.5099 15.3117 16.0593 15.4346 15.7469 15.7469C15.4346 16.0593 15.3117 16.5099 15.0659 17.4111C14.2405 20.4375 13.8278 21.9508 12.9278 21.9988C12.0277 22.0469 11.4604 20.5969 10.3256 17.6969L8.35811 12.669C7.17004 9.63279 6.57601 8.1147 7.34535 7.34535C8.1147 6.57601 9.63279 7.17004 12.669 8.35811Z"
let rays = "M9 4V2M5 5L3.5 3.5M4 9H2M5 13L3.5 14.5M14.5 3.5L13 5"

/// An SVG path of absolute moves, lines and cubic curves, as those two are written.
func path(_ d: String) -> CGPath {
    let path = CGMutablePath()
    var words: [String] = []
    var word = ""
    for ch in d {
        if ch.isLetter {
            if !word.isEmpty { words.append(word); word = "" }
            words.append(String(ch))
        } else if ch == " " || ch == "," {
            if !word.isEmpty { words.append(word); word = "" }
        } else {
            word.append(ch)
        }
    }
    if !word.isEmpty { words.append(word) }
    var at = 0
    var now = CGPoint.zero
    func number() -> CGFloat { defer { at += 1 }; return CGFloat(Double(words[at])!) }
    while at < words.count {
        let command = words[at]
        at += 1
        switch command {
        case "M": now = CGPoint(x: number(), y: number()); path.move(to: now)
        case "L": now = CGPoint(x: number(), y: number()); path.addLine(to: now)
        case "H": now = CGPoint(x: number(), y: now.y); path.addLine(to: now)
        case "V": now = CGPoint(x: now.x, y: number()); path.addLine(to: now)
        case "C":
            let one = CGPoint(x: number(), y: number())
            let two = CGPoint(x: number(), y: number())
            now = CGPoint(x: number(), y: number())
            path.addCurve(to: now, control1: one, control2: two)
        case "Z": path.closeSubpath()
        default: fatalError("not read: \(command)")
        }
    }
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
        break
    }
    if let body {
        if kind == .mac {
            cx.saveGState()
            cx.setShadow(offset: CGSize(width: 0, height: -12), blur: 30, color: color(0x1b1a5c, 0.35))
            cx.addPath(body)
            cx.setFillColor(color(0x5b8cf8))
            cx.fillPath()
            cx.restoreGState()
        }
        sky(cx, body, rich)
    }

    // The pointer and its rays, from the grid of 24. Small, they are drawn larger and bolder.
    let scale: CGFloat = kind == .template ? 46 : small ? 38 : 29
    let middle = CGPoint(x: 12, y: 12)
    var place = CGAffineTransform(translationX: 512 - middle.x * scale, y: 512 - middle.y * scale).scaledBy(x: scale, y: scale)
    let sharp = path(cursor).copy(using: &place)!
    let arrow = sharp.union(sharp.copy(strokingWithWidth: 1.5 * scale, lineCap: .round, lineJoin: .round, miterLimit: 10))
    let ray = path(rays).copy(using: &place)!
    let rayWidth: CGFloat = (kind == .template || small ? 2.2 : 1.6) * scale
    let tip = CGPoint(x: 7.3, y: 7.3).applying(place)

    if rich {
        // Light where it points, and the rays, bright as sparks.
        cx.saveGState()
        cx.addPath(body!)
        cx.clip()
        glow(cx, 0xffffff, 0.7, at: tip, radius: 230)
        cx.setShadow(offset: .zero, blur: 18, color: color(0xffffff, 0.9))
        cx.addPath(ray)
        cx.setStrokeColor(color(0xffffff))
        cx.setLineWidth(rayWidth)
        cx.setLineCap(.round)
        cx.strokePath()
        cx.restoreGState()

        // Deep blue, lit from above, with a glow of violet under it.
        let box = arrow.boundingBox
        cx.saveGState()
        cx.setShadow(offset: CGSize(width: 0, height: -26), blur: 70, color: color(0x3b2fd6, 0.65))
        cx.addPath(arrow)
        cx.setFillColor(color(0x0b1450))
        cx.fillPath()
        cx.restoreGState()
        cx.saveGState()
        cx.addPath(arrow)
        cx.clip()
        cx.drawLinearGradient(
            gradient([color(0x2b3a8f), color(0x111a5c), color(0x080d3a)], [0, 0.5, 1]),
            start: CGPoint(x: box.minX, y: box.minY), end: CGPoint(x: box.maxX, y: box.maxY), options: [])
        let lit = CGPoint(x: box.minX + box.width * 0.25, y: box.minY + box.height * 0.25)
        cx.drawRadialGradient(
            gradient([color(0xffffff, 0.22), color(0xffffff, 0)], [0, 1]), startCenter: lit, startRadius: 0, endCenter: lit,
            endRadius: box.width * 0.5, options: [])
        cx.restoreGState()
        glass(cx, body!)
    } else {
        let ink = kind == .template ? color(0x000000) : color(0x0b1450)
        cx.addPath(arrow)
        cx.setFillColor(ink)
        cx.fillPath()
        cx.addPath(ray)
        cx.setStrokeColor(ink)
        cx.setLineWidth(rayWidth)
        cx.setLineCap(.round)
        cx.strokePath()
    }
    return cx.makeImage()!
}

/// A glow of `hex`, strongest at `at` and gone `radius` from it.
func glow(_ cx: CGContext, _ hex: UInt32, _ alpha: CGFloat, at: CGPoint, radius: CGFloat) {
    cx.drawRadialGradient(
        gradient([color(hex, alpha), color(hex, 0)], [0, 1]), startCenter: at, startRadius: 0, endCenter: at, endRadius: radius,
        options: [])
}

/// The plate: blues running into cyan, with violet and a little rose low on the right, as a sky is
/// near the sun.
func sky(_ cx: CGContext, _ body: CGPath, _ rich: Bool) {
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    cx.drawLinearGradient(
        gradient([color(0x3f6df5), color(0x58a4fa), color(0x7fd8fc)], [0, 0.55, 1]), start: CGPoint(x: 120, y: 80),
        end: CGPoint(x: 760, y: 980), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    glow(cx, 0x3346e8, 0.8, at: CGPoint(x: 180, y: 160), radius: 480)
    glow(cx, 0x6ee7ff, 0.9, at: CGPoint(x: 120, y: 960), radius: 520)
    glow(cx, 0xd9f0ff, 0.85, at: CGPoint(x: 960, y: 150), radius: 460)
    if rich {
        glow(cx, 0xa78bfa, 0.75, at: CGPoint(x: 900, y: 860), radius: 420)
        glow(cx, 0xf9a8d4, 0.55, at: CGPoint(x: 700, y: 1000), radius: 320)
    }
    cx.restoreGState()
}

/// Glass over the top of the plate, as a lens catches light: a bright curve that fades down, and a
/// rim.
func glass(_ cx: CGContext, _ body: CGPath) {
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    let box = body.boundingBox
    // The curve of the glass: an ellipse wider than the plate, its lower edge a gentle arc.
    let lens = CGPath(ellipseIn: CGRect(x: box.minX - box.width * 0.35, y: box.minY - box.height * 0.62, width: box.width * 1.7, height: box.height * 1.05), transform: nil)
    cx.addPath(lens)
    cx.clip()
    cx.drawLinearGradient(
        gradient([color(0xffffff, 0.4), color(0xffffff, 0.03)], [0, 1]), start: CGPoint(x: 0, y: box.minY),
        end: CGPoint(x: 0, y: box.minY + box.height * 0.43), options: [])
    cx.restoreGState()
    cx.saveGState()
    cx.addPath(body)
    cx.clip()
    cx.addPath(body)
    cx.setLineWidth(12)
    cx.setStrokeColor(color(0xffffff, 0.5))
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
