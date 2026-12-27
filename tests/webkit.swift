// The page in the engine of this Mac's Safari, opened from the disk.   webkit index.html OUT.png
import AppKit
import WebKit
let a = CommandLine.arguments, page = URL(fileURLWithPath: a[1]), app = NSApplication.shared; app.setActivationPolicy(.prohibited)
class Down: NSObject, WKNavigationDelegate, WKDownloadDelegate, WKUIDelegate {
  var got: URL?
  func webView(_ w: WKWebView, decidePolicyFor n: WKNavigationAction, preferences p: WKWebpagePreferences, decisionHandler d: @escaping @MainActor (WKNavigationActionPolicy, WKWebpagePreferences) -> Void) { d(n.shouldPerformDownload ? .download : .allow, p) }
  func webView(_ w: WKWebView, navigationAction: WKNavigationAction, didBecome d: WKDownload) { d.delegate = self }
  func download(_ d: WKDownload, decideDestinationUsing r: URLResponse, suggestedFilename n: String, completionHandler h: @escaping @MainActor (URL?) -> Void) { let u = URL(fileURLWithPath: a[2] + ".download.zip"); try? FileManager.default.removeItem(at: u); got = u; h(u) }
}
let c = WKWebViewConfiguration(); c.websiteDataStore = .nonPersistent()
let w = WKWebView(frame: NSRect(x: 0, y: 0, width: 1440, height: 900), configuration: c), d = Down(); w.navigationDelegate = d; w.uiDelegate = d
let win = NSWindow(contentRect: NSRect(x: -5000, y: -5000, width: 1440, height: 900), styleMask: .borderless, backing: .buffered, defer: false); win.contentView = w
func js(_ s: String) async -> String { do { let r = try await w.callAsyncJavaScript(s, contentWorld: .page); return r.map { "\($0)" } ?? "" } catch { return "ERROR \(error)" } }
Task { @MainActor in
  w.loadFileURL(page, allowingReadAccessTo: page.deletingLastPathComponent())
  var ready = ""; for _ in 0..<200 { try? await Task.sleep(nanoseconds: 50_000_000); ready = await js("return document.documentElement.dataset.ready || (typeof live !== 'undefined' && live.old ? 'old' : '')"); if ready == "1" || ready == "old" { break } }
  let rest = "for(let i=0;i<200&&(busy||again);i++)await new Promise(r=>setTimeout(r,50));" // until every part of the mix is there
  _ = await js(rest + "return ''")
  print("ready:", ready, "|", await js("return navigator.userAgent"))
  print("mix:", await js("return JSON.stringify({ fam: MIX.fam, styles: MIX.made.length, fault: live.fault, cell: CELL, arabic: cells('مرحبا'), sign: cells('=>'), closed: $('#get').disabled })"))
  print("joined signs drawn:", await js("const p=(s,f,k)=>{const c=document.createElement('canvas');c.width=200;c.height=120;const x=c.getContext('2d');x.font='60px '+f;if(k)[...s].forEach((q,i)=>x.fillText(q,10+i*60*CELL,80));else x.fillText(s,10,80);return c.toDataURL()};return p('=>',MIX.fam)!==p('=>',MIX.fam,1)"))
  print("click:", await js("$('input[name=letters][value=fira]').click(); await new Promise(r=>setTimeout(r,100)); \(rest) return $('#legend .g-l').textContent + ' ' + MIX.fam + ' ' + live.fault"))
  print("send:", await js("try { await fetch('https://example.org/x'); return 'SENT' } catch { return 'refused' }"))
  print("own .zip:", await js("const b=Uint8Array.from(atob(z),c=>c.charCodeAt(0));await drop([new File([b],'Halberd-1.0.zip')],'auto');await new Promise(r=>setTimeout(r,100));\(rest)return L().name+' '+live.fault+' '+OWN.letters.slots.map(s=>s&&s.file).join()".replacingOccurrences(of: "atob(z)", with: "atob('\((try! Data(contentsOf: page.deletingLastPathComponent().appendingPathComponent("../.tmp/files/Halberd-1.0.zip"))).base64EncodedString())')")))
  if let i = try? await w.takeSnapshot(configuration: nil), let t = i.tiffRepresentation, let b = NSBitmapImageRep(data: t) { try? b.representation(using: .png, properties: [:])?.write(to: URL(fileURLWithPath: a[2])) }
  _ = await js("$('#get').click(); await new Promise(r=>setTimeout(r,1200)); return ''"); print("window:", await js("return $('#dlgt').textContent"), "| download:", d.got.map { (try? Data(contentsOf: $0).count) ?? 0 } ?? 0, "bytes"); exit(0)
}
DispatchQueue.main.asyncAfter(deadline: .now() + 60) { print("too slow"); exit(1) }
app.run()
