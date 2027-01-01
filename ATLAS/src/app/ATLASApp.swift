import AppKit
import SwiftUI

@main
struct ATLASApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var delegate

    var body: some Scene {
        WindowGroup("ATLAS") {
            ContentView()
        }
    }
}

/// `swift run` starts the program without an app bundle. macOS then leaves it
/// behind the other windows and without a menu, unless it asks for them.
final class AppDelegate: NSObject, NSApplicationDelegate {
    func applicationDidFinishLaunching(_ notification: Notification) {
        NSApplication.shared.setActivationPolicy(.regular)
        NSApplication.shared.activate(ignoringOtherApps: true)
    }
}
