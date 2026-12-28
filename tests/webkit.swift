// The page in the engine of this Mac's Safari, opened from the disk, without a window.   webkit dist/fontgraft.html FOLDER
// Into FOLDER: start-LANG-computer.png and start-LANG-phone.png, dropped.png, mix.zip (one choice, then the button) and dropped.zip (a dropped font, then the button).
// tests/same-zip.mjs does the same in Chrome and compares the two .zip files byte for byte.
import AppKit
import CryptoKit
import WebKit
let a = CommandLine.arguments, page = URL(fileURLWithPath: a[1]), out = URL(fileURLWithPath: a[2]), app = NSApplication.shared; app.setActivationPolicy(.prohibited)
try? FileManager.default.createDirectory(at: out, withIntermediateDirectories: true)
class Down: NSObject, WKNavigationDelegate, WKDownloadDelegate, WKUIDelegate {
  var next = "", done = false
  func webView(_ w: WKWebView, decidePolicyFor n: WKNavigationAction, preferences p: WKWebpagePreferences, decisionHandler d: @escaping @MainActor (WKNavigationActionPolicy, WKWebpagePreferences) -> Void) { d(n.shouldPerformDownload ? .download : .allow, p) }
  func webView(_ w: WKWebView, navigationAction: WKNavigationAction, didBecome d: WKDownload) { d.delegate = self }
  func download(_ d: WKDownload, decideDestinationUsing r: URLResponse, suggestedFilename n: String, completionHandler h: @escaping @MainActor (URL?) -> Void) { let u = out.appendingPathComponent(next); try? FileManager.default.removeItem(at: u); h(u) }
  func downloadDidFinish(_ d: WKDownload) { done = true }
}
let d = Down(), rest = "for(let i=0;i<200&&(busy||again);i++)await new Promise(r=>setTimeout(r,50));" // until every part of the mix is there
@MainActor final class Tab {
  let w: WKWebView, win: NSWindow
  init(_ wide: Double, _ high: Double) {
    let c = WKWebViewConfiguration(); c.websiteDataStore = .nonPersistent(); let r = NSRect(x: 0, y: 0, width: wide, height: high); w = WKWebView(frame: r, configuration: c); w.navigationDelegate = d; w.uiDelegate = d
    win = NSWindow(contentRect: NSRect(x: -5000, y: -5000, width: wide, height: high), styleMask: .borderless, backing: .buffered, defer: false); win.contentView = w
  }
  func js(_ s: String) async -> String { do { let r = try await w.callAsyncJavaScript(s, contentWorld: .page); return r.map { "\($0)" } ?? "" } catch { return "ERROR \(error)" } }
  func open(_ q: String) async -> String {
    w.loadFileURL(URL(string: page.absoluteString + q)!, allowingReadAccessTo: page.deletingLastPathComponent())
    var ready = ""; for _ in 0..<200 { try? await Task.sleep(nanoseconds: 50_000_000); ready = await js("return document.documentElement.dataset.ready || (typeof live !== 'undefined' && live.old ? 'old' : '')"); if ready == "1" || ready == "old" { break } }
    _ = await js(rest + "return ''"); return ready
  }
  func shot(_ n: String) async { // nothing moves in a hidden window, so every movement is finished by hand
    _ = await js("document.getAnimations().forEach(x=>{try{x.finish()}catch{}});await new Promise(r=>setTimeout(r,200));return ''")
    if let i = try? await w.takeSnapshot(configuration: nil), let t = i.tiffRepresentation, let b = NSBitmapImageRep(data: t) { try? b.representation(using: .png, properties: [:])?.write(to: out.appendingPathComponent(n)) }
  }
  func get(_ n: String) async -> String {
    d.next = n; d.done = false; _ = await js("$('#get').click(); return ''"); for _ in 0..<200 where !d.done { try? await Task.sleep(nanoseconds: 50_000_000) }
    let title = await js("const s=$('#dlgt').textContent; $('#shut').click(); return s"), b = d.done ? (try? Data(contentsOf: out.appendingPathComponent(n))) ?? Data() : Data()
    return "\(title) | \(b.count) bytes | " + SHA256.hash(data: b).map { String(format: "%02x", $0) }.joined()
  }
}
Task { @MainActor in
  for (l, n, x, y) in [("en", "computer", 1440.0, 900.0), ("ar", "computer", 1440, 900), ("en", "phone", 390, 844), ("ar", "phone", 390, 844)] {
    let t = Tab(x, y), r = await t.open("?fresh&lang=\(l)"); await t.shot("start-\(l)-\(n).png")
    print("start \(l) \(n): \(r) |", await t.js("return [document.documentElement.dir, 'sideways ' + (document.documentElement.scrollWidth - innerWidth), 'fault ' + live.fault, $('#lic').textContent, $('#get').textContent].join(' | ')"))
  }
  // On the Arabic page "=>" has to be one sign too. The same text with the joined signs forbidden has to look different.
  let arabic = Tab(600, 300); _ = await arabic.open("?fresh&lang=ar")
  func drawn(_ css: String) async -> Data { _ = await arabic.js("let e=$('#probe');if(!e){e=document.createElement('div');e.id='probe';e.className='mix';e.dir='ltr';document.body.append(e)}e.style.cssText='position:fixed;inset:0;z-index:99;background:#fff;color:#000;font-size:90px;\(css)';e.innerHTML='<span>=&gt;</span>';await new Promise(r=>setTimeout(r,200));return ''"); return (try? await arabic.w.takeSnapshot(configuration: nil))?.tiffRepresentation ?? Data() }
  let joined = await drawn(""), single = await drawn("font-variant-ligatures:none"); print("joined on the Arabic page:", !joined.isEmpty && joined != single)
  _ = await arabic.js("$('#probe').remove();return ''"); let pic = await arabic.js("return picture(document.createElement('canvas')).toDataURL().split(',')[1]"); try? Data(base64Encoded: pic)?.write(to: out.appendingPathComponent("saved-ar.png"))
  let t = Tab(1440, 900), ready = await t.open("?fresh&lang=en")
  print("ready:", ready, "|", await t.js("return navigator.userAgent"))
  print("mix:", await t.js("return JSON.stringify({ fam: MIX.fam, styles: MIX.made.length, fault: live.fault, cell: CELL, arabic: cells('مرحبا'), sign: cells('=>'), closed: $('#get').disabled })"))
  print("joined signs drawn:", await t.js("const p=(s,f,k)=>{const c=document.createElement('canvas');c.width=200;c.height=120;const x=c.getContext('2d');x.font='60px '+f;if(k)[...s].forEach((q,i)=>x.fillText(q,10+i*60*CELL,80));else x.fillText(s,10,80);return c.toDataURL()};return p('=>',MIX.fam)!==p('=>',MIX.fam,1)"))
  print("click:", await t.js("$('input[name=letters][value=fira]').click(); await new Promise(r=>setTimeout(r,100)); \(rest) return $('#legend .g-l').textContent + ' ' + MIX.fam + ' ' + live.fault"))
  print("send:", await t.js("try { await fetch('https://example.org/x'); return 'SENT' } catch { return 'refused' }"))
  print("mix.zip:", await t.get("mix.zip"))
  // A link of somebody else in the open page, a mix without Arabic, and back to the own mix. link.png: "=>" after an Arabic word has to stay two single signs.
  let l = Tab(1440, 900); _ = await l.open("?fresh&lang=en")
  let says = "\(rest)o.push([S.letters,S.zero,S.arabic,!$('#linked').hidden].join());"
  print("link:", await l.js("const o=[];$('input[name=letters][value=fira]').click();$('input[name=zero][value=slash]').click();\(says)location.hash='letters=jb&arabic=none&zero=dot';await new Promise(r=>setTimeout(r,200));\(says)$('#lineown button').click();\(rest)o.push(S.lh);V.sample='own';V.code='print(\"صباح الخير\", \"=>\", x)\\nx = \"سلام\" => y >= z';draw();return o.join(' ')"))
  await l.shot("link.png"); print("own mix again:", await l.js("const o=[];$('#mineback').click();\(says)return o.join(' ')+' '+live.fault"))
  let zip = (try? Data(contentsOf: page.deletingLastPathComponent().appendingPathComponent("../.tmp/files/Halberd-1.0.zip")))?.base64EncodedString() ?? ""
  print("own .zip:", await t.js("const b=Uint8Array.from(atob('\(zip)'),c=>c.charCodeAt(0));await drop([new File([b],'Halberd-1.0.zip')],'auto');await new Promise(r=>setTimeout(r,100));\(rest)return L().name+' '+live.fault+' '+OWN.letters.slots.map(s=>s&&s.file).join()"))
  await t.shot("dropped.png"); print("dropped.zip:", await t.get("dropped.zip")); exit(0)
}
DispatchQueue.main.asyncAfter(deadline: .now() + 240) { print("too slow"); exit(1) }
app.run()
