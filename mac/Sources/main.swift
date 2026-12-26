import AppKit

let arguments = CommandLine.arguments
var checks: SelfTest?
var place = FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
    .appendingPathComponent("DocGit")
if let at = arguments.firstIndex(of: "--self-test"), arguments.indices.contains(at + 1) {
    let folder = URL(fileURLWithPath: arguments[at + 1])
    place = folder.appendingPathComponent("app-" + UUID().uuidString)
    checks = SelfTest(folder: folder)
}

let application = NSApplication.shared
application.setActivationPolicy(.regular)
guard let host = Host(folder: place) else {
    let alert = NSAlert()
    Words.french = Locale.preferredLanguages.first?.hasPrefix("fr") == true
    alert.messageText = Words.now.cannotStart
    alert.informativeText = Words.now.cannotStartText
    alert.runModal()
    exit(1)
}
let app = App(host: host)
app.checks = checks
application.delegate = app
application.run()
