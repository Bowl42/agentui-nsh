// Validates every QR module center and the four-module quiet zone in both native appearances.
// Run: swift tests/qr-pixels.swift out/qr-pixels.log (after qr-pixels.native.js).
import AppKit
import Foundation
let log = try String(contentsOfFile: CommandLine.arguments[1], encoding: .utf8)
var checked = 0
for line in log.components(separatedBy: "\n") {
    guard let range = line.range(of: "QR_GEOMETRY ") else { continue }
    let json = Data(line[range.upperBound...].utf8)
    let record = try JSONSerialization.jsonObject(with: json) as! [String: Any]
    let bitmap = NSBitmapImageRep(data: try Data(contentsOf: URL(fileURLWithPath: record["path"] as! String)))!
    let scale = Double(bitmap.pixelsWide) / (record["width"] as! Double)
    let matrices = record["matrices"] as! [[[Bool]]]
    let boxes = record["boxes"] as! [[String: Double]]
    for (index, matrix) in matrices.enumerated() {
        let box = boxes[index], side = matrix.count + 8
        for y in 0..<side { for x in 0..<side {
            let px = Int((box["x"]! + (Double(x) + 0.5) * box["width"]! / Double(side)) * scale)
            let py = Int((box["y"]! + (Double(y) + 0.5) * box["height"]! / Double(side)) * scale)
            let c = bitmap.colorAt(x: px, y: py)!.usingColorSpace(.deviceRGB)!
            let luminance = 0.2126 * c.redComponent + 0.7152 * c.greenComponent + 0.0722 * c.blueComponent
            let dark = x >= 4 && y >= 4 && x < side - 4 && y < side - 4 && matrix[y - 4][x - 4]
            precondition(dark ? luminance < 0.2 : luminance > 0.9, "Incorrect QR pixel at \(index):\(x),\(y)")
        }}
        checked += 1
    }
}
precondition(checked == 6, "Expected three matrices in both appearances")
print("QR Modules and Plate: six native matrices and quiet zones verified")
