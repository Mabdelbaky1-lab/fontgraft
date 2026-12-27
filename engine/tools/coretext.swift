// Second judge: asks CoreText for the same numbers as core/examples/dump.rs, and compares.   coretext FONT INDEX NUMBERS.txt [WEIGHT]
import Foundation
import CoreText
let a = CommandLine.arguments
let lines = try! String(contentsOfFile: a[3], encoding: .utf8).split(separator: "\n")
let first = lines[0].split(separator: " "), upem = Double(first[0])!
guard let list = CTFontManagerCreateFontDescriptorsFromURL(URL(fileURLWithPath: a[1]) as CFURL) as? [CTFontDescriptor], list.count > Int(a[2])! else { print("CoreText cannot open it"); exit(1) }
var d = list[Int(a[2])!]
if a.count > 4 { d = CTFontDescriptorCreateCopyWithVariation(d, 0x77676874 as CFNumber, CGFloat(Double(a[4])!)) }
let f = CTFontCreateWithFontDescriptor(d, CGFloat(upem), nil)
if abs(Double(CTFontGetUnitsPerEm(f)) - upem) > 0.1 { print("other units"); exit(1) }
var bad = 0, seen = 0, worst = 0.0, damaged = 0
for l in lines.dropFirst() {
  let p = l.split(separator: " "); var g = CGGlyph(Int(p[0])!)
  if p[1] == "damaged" { damaged += 1; continue }
  let v = p.dropFirst().map { Double($0)! }
  var s = CGSize.zero; CTFontGetAdvancesForGlyphs(f, .horizontal, &g, &s, 1)
  var b = CGRect.zero, area = 0.0
  if let path = CTFontCreatePathForGlyph(f, g, nil), !path.isEmpty {
    b = path.boundingBoxOfPath
    var c = CGPoint.zero, st = CGPoint.zero
    func cr(_ p: CGPoint, _ q: CGPoint) -> Double { Double(p.x * q.y - q.x * p.y) }
    path.applyWithBlock { e in let q = e.pointee.points
      switch e.pointee.type {
      case .moveToPoint: area += cr(c, st) / 2; c = q[0]; st = c
      case .addLineToPoint: area += cr(c, q[0]) / 2; c = q[0]
      case .addQuadCurveToPoint: area += cr(c, q[1]) / 2 + (cr(c, q[0]) + cr(q[0], q[1]) - cr(c, q[1])) / 3; c = q[1]
      case .addCurveToPoint: area += (6 * cr(c, q[0]) + 3 * cr(c, q[1]) + cr(c, q[2]) + 3 * cr(q[0], q[1]) + 3 * cr(q[0], q[2]) + 6 * cr(q[1], q[2])) / 20; c = q[2]
      case .closeSubpath: area += cr(c, st) / 2; c = st
      @unknown default: break } }
    area += cr(c, st) / 2
  }
  seen += 1
  let e = [abs(Double(s.width) - v[0]), abs(Double(b.minX) - v[1]), abs(Double(b.minY) - v[2]), abs(Double(b.maxX) - v[3]), abs(Double(b.maxY) - v[4])].max()!
  let tol = upem * 0.0012 + 0.6, ae = abs(abs(area) - v[5])
  worst = max(worst, e)
  if e > tol || ae > max(60 * upem / 1000, abs(area) * 0.006) { bad += 1; if bad < 4 { print("  glyph", g, "CoreText", Double(s.width), b.minX, b.minY, b.maxX, b.maxY, Int(abs(area)), "engine", v) } }
}
print(bad == 0 ? "ok " : "BAD", a[1].split(separator: "/").last!, a[2], a.count > 4 ? a[4] : "", "\(seen) glyphs, \(bad) differ, \(damaged) damaged, worst \(String(format: "%.2f", worst))")
