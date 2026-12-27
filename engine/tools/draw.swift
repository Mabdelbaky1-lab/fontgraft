// Draws lines of text with a font file through CoreText.   draw FONT OUT.png SIZE LINE...     A line that starts with "rtl:" runs from right to left.
import Foundation
import CoreText
import CoreGraphics
import ImageIO
let a = CommandLine.arguments
let size = CGFloat(Double(a[3])!)
guard let list = CTFontManagerCreateFontDescriptorsFromURL(URL(fileURLWithPath: a[1]) as CFURL) as? [CTFontDescriptor], let d0 = list.first else { print("CoreText refuses", a[1]); exit(1) }
// No other font may help out: missing signs must show as missing.
let d = CTFontDescriptorCreateCopyWithAttributes(d0, [kCTFontCascadeListAttribute: [CTFontDescriptorCreateWithNameAndSize("LastResort" as CFString, 0)]] as CFDictionary)
let f = CTFontCreateWithFontDescriptor(d, size, nil)
let traits = CTFontGetSymbolicTraits(f)
print(CTFontCopyFullName(f), "| family", CTFontCopyFamilyName(f), "| fixed", traits.contains(.traitMonoSpace), "bold", traits.contains(.traitBold), "italic", traits.contains(.traitItalic), "| line", CTFontGetAscent(f) + CTFontGetDescent(f) + CTFontGetLeading(f))
let lh = ceil(CTFontGetAscent(f) + CTFontGetDescent(f)), w = 1500, h = Int(lh) * (a.count - 4) + 20
let c = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
c.setFillColor(CGColor(red: 1, green: 1, blue: 1, alpha: 1)); c.fill(CGRect(x: 0, y: 0, width: w, height: h)); c.setFillColor(CGColor(red: 0, green: 0, blue: 0, alpha: 1))
for (i, s) in a[4...].enumerated() {
  let rtl = s.hasPrefix("rtl:"), text = rtl ? String(s.dropFirst(4)) : s
  let l = CTLineCreateWithAttributedString(NSAttributedString(string: text, attributes: [NSAttributedString.Key(kCTFontAttributeName as String): f]))
  let y = CGFloat(h) - 10 - lh * CGFloat(i) - CTFontGetAscent(f), wide = CTLineGetTypographicBounds(l, nil, nil, nil)
  c.textPosition = CGPoint(x: rtl ? CGFloat(w) - 10 - CGFloat(wide) : 10, y: y); CTLineDraw(l, c)
}
let to = CGImageDestinationCreateWithURL(URL(fileURLWithPath: a[2]) as CFURL, "public.png" as CFString, 1, nil)!
CGImageDestinationAddImage(to, c.makeImage()!, nil); CGImageDestinationFinalize(to)
