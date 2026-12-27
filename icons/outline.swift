// Strokes become outlines, overlaps are joined, curves become the kind that TrueType knows.   outline paths.json WIDTH > outlines.json
import Foundation
import CoreGraphics
let a = CommandLine.arguments, width = CGFloat(Double(a[2])!)
let all = try! JSONSerialization.jsonObject(with: Data(contentsOf: URL(fileURLWithPath: a[1]))) as! [[String: Any]]
func path(_ v: Any?) -> CGMutablePath {
  let p = CGMutablePath()
  for c in v as! [[Any]] {
    let n = c.dropFirst().map { CGFloat(($0 as! NSNumber).doubleValue) }
    switch c[0] as! String {
    case "M": p.move(to: CGPoint(x: n[0], y: n[1]))
    case "L": p.addLine(to: CGPoint(x: n[0], y: n[1]))
    case "C": p.addCurve(to: CGPoint(x: n[4], y: n[5]), control1: CGPoint(x: n[0], y: n[1]), control2: CGPoint(x: n[2], y: n[3]))
    default: p.closeSubpath()
    }
  }
  return p
}
var out: [[String: Any]] = []
for i in all {
  let s = path(i["stroke"]), f = path(i["fill"])
  var whole: CGPath = f
  if !s.isEmpty { let o = s.copy(strokingWithWidth: width, lineCap: .butt, lineJoin: .miter, miterLimit: 10).normalized(using: .winding); whole = f.isEmpty ? o : o.union(f.normalized(using: .winding), using: .winding) } else { whole = f.normalized(using: .winding) }
  var lines: [[[Double]]] = [], now: [[Double]] = [], at = CGPoint.zero
  func put(_ p: CGPoint, _ on: Double) { now.append([Double(p.x), Double(p.y), on]); at = p }
  whole.applyWithBlock { e in
    let e = e.pointee, p = e.points
    switch e.type {
    case .moveToPoint: if now.count > 2 { lines.append(now) }; now = []; put(p[0], 1)
    case .addLineToPoint: put(p[0], 1)
    case .addQuadCurveToPoint: put(p[0], 0); put(p[1], 1)
    case .addCurveToPoint:
      let (a, b, c, d) = (at, p[0], p[1], p[2]), n = 4
      func q(_ t: CGFloat) -> (CGPoint, CGPoint) { // point and direction
        let u = 1 - t; func k(_ f: (CGPoint) -> CGFloat) -> (CGFloat, CGFloat) { (u*u*u*f(a)+3*u*u*t*f(b)+3*u*t*t*f(c)+t*t*t*f(d), 3*u*u*(f(b)-f(a))+6*u*t*(f(c)-f(b))+3*t*t*(f(d)-f(c))) }
        let x = k { $0.x }, y = k { $0.y }; return (CGPoint(x: x.0, y: y.0), CGPoint(x: x.1, y: y.1)) }
      for i in 0..<n { let h = 1 / CGFloat(n), (s, ds) = q(CGFloat(i) * h), (z, dz) = q(CGFloat(i + 1) * h)
        put(CGPoint(x: (s.x + z.x) / 2 + (ds.x - dz.x) * h / 4, y: (s.y + z.y) / 2 + (ds.y - dz.y) * h / 4), 0); put(z, 1) }
    default: break
    }
  }
  if now.count > 2 { lines.append(now) }
  out.append(["code": i["code"]!, "lines": lines])
}
FileHandle.standardOutput.write(try! JSONSerialization.data(withJSONObject: out))
