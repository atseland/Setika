// WKWebView-prøve av webappen (docs/webapp.md «Safe Exam Browser»): en stedfortreder for Safe Exam
// Browser på macOS, som bruker WKWebView med standard lager. Dette er ikke SEB. Ikke i pre-push.
//
//   pnpm -C ui build:web && pnpm -C ui serve:web &
//   swift ui/e2e-ekte/wkwebview.swift http://127.0.0.1:4173 [--seb]
//
// `--seb` setter `window.SafeExamBrowser` ved dokumentstart, som SEB gjør
// (`SEBAbstractModernWebView.swift`). Prøven logger isoleringen, om appen kommer opp og regner,
// hva `window.print()` gjør, og om arbeidet står etter en omlasting slik SEB gjør den
// (`load(url)` etter tømt hurtigbuffer, ikke `reload`). Lageret til prøven tømmes først.
import AppKit
import WebKit

let arguments = CommandLine.arguments
guard arguments.count > 1, let url = URL(string: arguments[1]) else {
  print("bruk: swift wkwebview.swift <url> [--seb]")
  exit(2)
}

final class Log: NSObject, WKScriptMessageHandler, WKNavigationDelegate {
  var finished = 0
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
// Feil fra siden ut i terminalen.
var script = """
  const say = (text) => window.webkit.messageHandlers.log.postMessage(text);
  addEventListener("error", (e) => say("feil: " + e.message));
  addEventListener("unhandledrejection", (e) => say("avvist: " + String(e.reason)));
  const original = console.error;
  console.error = (...args) => { say("console.error: " + args.map(String).join(" ")); original(...args); };
  addEventListener("beforeprint", () => say("beforeprint"));
  addEventListener("afterprint", () => say("afterprint"));
  """
if arguments.contains("--seb") {
  script += "\nwindow.SafeExamBrowser = { version: 'prøve', security: {} };"
}
content.addUserScript(
  WKUserScript(source: script, injectionTime: .atDocumentStart, forMainFrameOnly: true))

var cleared = false
configuration.websiteDataStore.removeData(
  ofTypes: WKWebsiteDataStore.allWebsiteDataTypes(), modifiedSince: .distantPast
) { cleared = true }
spin(10) { cleared }

let view = WKWebView(frame: NSRect(x: 0, y: 0, width: 1280, height: 800), configuration: configuration)
view.navigationDelegate = log
let window = NSWindow(
  contentRect: view.frame, styleMask: [.titled], backing: .buffered, defer: false)
window.contentView = view
window.orderBack(nil)

/// `return`-verdien til `body` i siden, eller en tekst som sier hvorfor den ikke kom.
func js(_ body: String, timeout: Double = 30) -> Any {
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

func load() {
  let before = log.finished
  view.load(URLRequest(url: url))
  spin(30) { log.finished > before }
}

func ready() -> Bool {
  spin(30) {
    js("return !!(window.__setikaRpc && document.querySelector('[role=tablist]'))", timeout: 5)
      as? Bool == true
  }
}

let outputs = """
  const reply = await window.__setikaRpc("cas_rows", {});
  return JSON.stringify(reply.ok ? reply.ok.map((row) => row.output?.text ?? null) : reply.error);
  """
func evaluate(_ row: Int, _ text: String) -> Any {
  js(
    """
    const reply = await window.__setikaRpc("cas_eval",
      { row: \(row), text: "\(text)", mode: "exact", request: \(100 + row) });
    return reply.error ? JSON.stringify(reply.error) : reply.ok.status;
    """)
}

print("== \(url.absoluteString) \(arguments.contains("--seb") ? "(window.SafeExamBrowser satt)" : "")")
load()
print("appen kom opp: \(ready())")
print("crossOriginIsolated: \(js("return String(globalThis.crossOriginIsolated)"))")
print("typeof SharedArrayBuffer: \(js("return typeof SharedArrayBuffer"))")
print("rad 1 «1+1»: \(evaluate(1, "1+1")), rader: \(js(outputs))")
print("rad 2 «a := 5»: \(evaluate(2, "a := 5")), rader: \(js(outputs))")
// Motoren tar kopien 300 ms etter siste endring.
spin(2) { false }

let state = """
  return JSON.stringify({
    type: performance.getEntriesByType("navigation")[0]?.type,
    historyLength: history.length,
    tab: sessionStorage.getItem("setika.tab"),
  });
  """
print("før omlasting: \(js(state))")
// Som SEBs omlasting (`reload()` i SEBAbstractModernWebView.swift): tøm hurtigbufferen, så `load`.
var emptied = false
WKWebsiteDataStore.default().removeData(
  ofTypes: [WKWebsiteDataTypeDiskCache, WKWebsiteDataTypeMemoryCache], modifiedSince: .distantPast
) { emptied = true }
spin(10) { emptied }
load()
print("appen kom opp etter load(url): \(ready())")
spin(1) { false }
print("etter load(url): \(js(state))")
print("rader etter load(url): \(js(outputs))")

let sheets = { "\(app.windows.count) vinduer, ark: \(window.attachedSheet != nil)" }
print("før window.print(): \(sheets())")
print(
  "window.print(): \(js("try { window.print(); return 'returnerte' } catch (e) { return 'kastet: ' + e }"))"
)
spin(2) { false }
print("etter window.print(): \(sheets())")
exit(0)
