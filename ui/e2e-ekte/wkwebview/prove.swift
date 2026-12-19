// Kjør JS i webappen i en WKWebView med standard lager: en stedfortreder for Safari-motoren i Safe
// Exam Browser på macOS (docs/webapp.md «Safe Exam Browser»). Dette er ikke SEB. Ikke i pre-push.
//
//   pnpm -C ui build:web && pnpm -C ui serve:web &
//   swift ui/e2e-ekte/wkwebview/prove.swift http://127.0.0.1:4173 [--seb] <steg> [<steg> …]
//
// Et steg er et JS-uttrykk eller `--reload`. Uttrykket (fra en fil: "$(cat fil.js)") kjøres i siden,
// ventes på (et løfte går fint) og logges. `--reload` laster om slik SEB gjør det (`load(url)` etter
// tømt hurtigbuffer, ikke `reload`). `--seb` setter `window.SafeExamBrowser` ved dokumentstart, som
// SEB gjør (`SEBAbstractModernWebView.swift`). Lageret til prøven tømmes først; med `--behold` tømmes
// bare det SEB tømmer ved start (cookies, SessionStorage, diskcache: `resetAllCookies` i
// `SEBBrowserController.m`), så en kjøring kan lese det en tidligere kjøring skrev (lagring.sh). Steget
// `--drep` dreper prosessen (SIGKILL), som et krasj i SEB. `--krasj-side` dreper innholdsprosessen til
// siden og laster om slik SEB gjør (`webViewWebContentProcessDidTerminate`). Etter hvert steg logges
// antall vinduer og om det står et ark, så en dialog fra `window.print()` synes.
import AppKit
import WebKit

var arguments = Array(CommandLine.arguments.dropFirst())
let seb = arguments.contains("--seb")
let keep = arguments.contains("--behold")
arguments.removeAll { $0 == "--seb" || $0 == "--behold" }
guard arguments.count > 1, let url = URL(string: arguments.removeFirst()) else {
  print("bruk: swift prove.swift <url> [--seb] <uttrykk | --reload> …")
  exit(2)
}

final class Log: NSObject, WKScriptMessageHandler, WKNavigationDelegate {
  var finished = 0
  var terminated = 0
  func webViewWebContentProcessDidTerminate(_: WKWebView) { terminated += 1 }
  func userContentController(_: WKUserContentController, didReceive message: WKScriptMessage) {
    print("  [side] \(message.body)")
  }
  func webView(_: WKWebView, didFinish _: WKNavigation!) { finished += 1 }
}

/// Kjør hovedløkken til `done` er sann eller tiden er ute.
@discardableResult
func spin(_ seconds: Double, _ done: () -> Bool) -> Bool {
  let end = Date().addingTimeInterval(seconds)
  while !done() {
    if Date() > end { return false }
    RunLoop.current.run(until: Date().addingTimeInterval(0.05))
  }
  return true
}

let app = NSApplication.shared
app.setActivationPolicy(.accessory)
let log = Log()
let configuration = WKWebViewConfiguration()
let content = configuration.userContentController
content.add(log, name: "log")
// Konsollen og feil fra siden ut i terminalen.
var script = """
  const say = (text) => window.webkit.messageHandlers.log.postMessage(text);
  addEventListener("error", (e) => say("feil: " + e.message));
  addEventListener("unhandledrejection", (e) => say("avvist: " + String(e.reason)));
  for (const level of ["log", "error"]) {
    const original = console[level];
    console[level] = (...args) => { say(level + ": " + args.map(String).join(" ")); original(...args); };
  }
  addEventListener("beforeprint", () => say("beforeprint"));
  addEventListener("afterprint", () => say("afterprint"));
  """
if seb {
  script += "\nwindow.SafeExamBrowser = { version: 'prøve', security: {} };"
}
content.addUserScript(
  WKUserScript(source: script, injectionTime: .atDocumentStart, forMainFrameOnly: true))

var cleared = false
let sebClears: Set<String> = [
  WKWebsiteDataTypeCookies, WKWebsiteDataTypeSessionStorage, WKWebsiteDataTypeDiskCache,
]
configuration.websiteDataStore.removeData(
  ofTypes: keep ? sebClears : WKWebsiteDataStore.allWebsiteDataTypes(), modifiedSince: .distantPast
) { cleared = true }
spin(10) { cleared }

let view = WKWebView(frame: NSRect(x: 0, y: 0, width: 1280, height: 800), configuration: configuration)
view.navigationDelegate = log
let window = NSWindow(
  contentRect: view.frame, styleMask: [.titled], backing: .buffered, defer: false)
window.contentView = view
window.orderBack(nil)

/// `return`-verdien til `body` i siden, eller en tekst som sier hvorfor den ikke kom.
func js(_ body: String, timeout: Double = 120) -> Any {
  var value: Any?
  view.callAsyncJavaScript(body, arguments: [:], in: nil, in: .page) { result in
    switch result {
    case .success(let ok): value = ok
    case .failure(let error):
      value = "JS-feil: \((error as NSError).userInfo["WKJavaScriptExceptionMessage"] ?? error)"
    }
  }
  spin(timeout) { value != nil }
  return value ?? "ikke svar innen \(Int(timeout)) s"
}

/// Last siden og vent til appen står klar.
func load() {
  let before = log.finished
  view.load(URLRequest(url: url))
  spin(30) { log.finished > before }
  let up = spin(30) {
    js("return !!(window.__setikaRpc && document.querySelector('[role=tablist]'))", timeout: 5)
      as? Bool == true
  }
  print("appen kom opp: \(up)")
}

print("== \(url.absoluteString) \(seb ? "(window.SafeExamBrowser satt)" : "")")
load()
for step in arguments {
  if step == "--drep" {
    print("> --drep (SIGKILL)")
    fflush(stdout)
    kill(getpid(), SIGKILL)
  }
  if step == "--krasj-side" {
    // Privat WebKit-API (`_webProcessIdentifier`): drep innholdsprosessen. SEB laster da om med `reload()` (under).
    let before = log.terminated
    let pid = (view.value(forKey: "_webProcessIdentifier") as? NSNumber)?.int32Value ?? 0
    print("> --krasj-side: innholdsprosessen \(pid) får SIGKILL")
    if pid > 0 { kill(pid, SIGKILL) }
    print("  innholdsprosessen død: \(spin(10) { log.terminated > before })")
  }
  if step == "--reload" || step == "--krasj-side" {
    // Som SEBs omlasting (`reload()` i SEBAbstractModernWebView.swift): tøm hurtigbufferen, så `load`.
    var emptied = false
    WKWebsiteDataStore.default().removeData(
      ofTypes: [WKWebsiteDataTypeDiskCache, WKWebsiteDataTypeMemoryCache],
      modifiedSince: .distantPast
    ) { emptied = true }
    spin(10) { emptied }
    print("> --reload")
    load()
    continue
  }
  let expression = step.trimmingCharacters(in: CharacterSet(charactersIn: "; \n"))
  print("> \(step)")
  let result = js(
    """
    const value = await (\(expression)
    );
    return typeof value === "string" ? value : String(JSON.stringify(value));
    """)
  spin(1) { false }
  print("  \(result)  [vinduer: \(app.windows.count), ark: \(window.attachedSheet != nil)]")
}
exit(0)
