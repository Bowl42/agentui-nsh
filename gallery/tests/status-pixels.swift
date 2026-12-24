// Native Tones/Grey: sampled ink and silhouettes distinguish dots, rings and diamonds.
// Run after status-paint.test.tsx on macOS: swift tests/status-pixels.swift
import AppKit
import Foundation
for scheme in ["light", "dark"] {
    let bitmap = NSBitmapImageRep(data: try Data(contentsOf: URL(fileURLWithPath: "out/status-\(scheme)-b.png")))!
    let scale = Double(bitmap.pixelsWide) / 600
    func pixel(_ x: Double, _ y: Double) -> [Int] {
        let c = bitmap.colorAt(x: Int(x * scale), y: Int(y * scale))!.usingColorSpace(.deviceRGB)!
        return [c.redComponent, c.greenComponent, c.blueComponent].map { Int(($0 * 255).rounded()) }
    }
    let background = pixel(2, 2)
    func ink(_ cx: Int, _ cy: Int) -> [Int] {
        var counts: [[Int]: Int] = [:]
        for y in cy-7..<cy+7 { for x in cx-7..<cx+7 {
            let c = pixel(Double(x), Double(y))
            if zip(c, background).map({ abs($0-$1) }).max()! > 25 { counts[c, default: 0] += 1 }
        }}
        return counts.max(by: { $0.value < $1.value })!.key
    }
    let colors = (0..<5).map { ink(24+32*$0, 24) }
    let greys = (0..<5).map { ink(24+32*$0, 56) }
    precondition(Set(colors).count == 5, "Five distinct inks: \(colors)")
    precondition(greys.allSatisfy { $0.max()! - $0.min()! <= 1 }, "Achromatic greys")
    precondition(greys[3] == greys[4] && greys[3] != greys[0], "Strong equal warning/danger")
    for y in [24.0, 56.0] {
        precondition(pixel(120,y) == background, "Hollow ring")
        precondition(pixel(152,y) != background && pixel(152,y-5) != background, "Diamond tips")
        precondition(pixel(24,y-5) == background, "Round dot does not reach diamond tip")
    }
    print("\(scheme): colored inks, grey inks, hollow ring and diamond passed")
}
