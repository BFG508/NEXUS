import AppKit
import SwiftUI
import XCTest
@testable import ATLASApp

/// Draws the window of the app and checks that it is not blank. With
/// ATLAS_SCREENSHOTS, the pictures are saved in that directory for a person to see.
@MainActor
final class WindowTests: XCTestCase {
    private var manifest: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("examples/run_manifest.json")
    }

    func testEverySectionIsDrawn() throws {
        let sizes = [NSSize(width: 640, height: 420), NSSize(width: 1440, height: 900)]
        for appearance in [NSAppearance.Name.aqua, .darkAqua] {
            for size in sizes {
                let suffix = "\(Int(size.width))-\(appearance == .aqua ? "light" : "dark")"
                try draw(ContentView(), size, appearance, name: "welcome-\(suffix)")
                for section in ContentView.SidebarItem.allCases {
                    let view = ContentView(url: manifest, selection: section)
                    try draw(view, size, appearance, name: "\(section.rawValue.lowercased())-\(suffix)")
                }
            }
        }
    }

    func testTheModelOpensARunAndReportsAnUnreadableOne() {
        let model = AppModel()
        model.load(url: manifest)
        XCTAssertNotNil(model.loadedRun)
        XCTAssertTrue(model.validation.isValid)
        XCTAssertNil(model.errorMessage)

        model.load(url: manifest.appendingPathExtension("missing"))
        XCTAssertNotNil(model.errorMessage)
    }

    private func draw(_ content: ContentView, _ size: NSSize, _ appearance: NSAppearance.Name, name: String) throws {
        _ = NSApplication.shared
        let window = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: [.titled, .resizable], backing: .buffered, defer: false
        )
        window.isReleasedWhenClosed = false
        window.appearance = NSAppearance(named: appearance)
        let host = NSHostingView(rootView: content)
        window.contentView = host
        window.setContentSize(size)
        window.orderFrontRegardless()
        defer { window.close() }
        RunLoop.main.run(until: Date(timeIntervalSinceNow: 1))

        XCTAssertLessThanOrEqual(host.frame.width, size.width + 1, "\(name) is wider than its window")
        let bitmap = try XCTUnwrap(host.bitmapImageRepForCachingDisplay(in: host.bounds))
        host.cacheDisplay(in: host.bounds, to: bitmap)

        var colors = Set<String>()
        for x in stride(from: 0, to: bitmap.pixelsWide, by: 3) {
            for y in stride(from: 0, to: bitmap.pixelsHigh, by: 3) {
                if let color = bitmap.colorAt(x: x, y: y) { colors.insert("\(color)") }
            }
        }
        XCTAssertGreaterThan(colors.count, 8, "\(name) looks blank")

        if let directory = ProcessInfo.processInfo.environment["ATLAS_SCREENSHOTS"] {
            let folder = URL(fileURLWithPath: directory, isDirectory: true)
            try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
            let file = folder.appendingPathComponent("\(name).png")
            // The view cannot draw the glass of the sidebar, so the picture comes
            // from the screen. Without a screen, the drawing of the view is saved.
            let capture = Process()
            capture.executableURL = URL(fileURLWithPath: "/usr/sbin/screencapture")
            capture.arguments = ["-x", "-o", "-l\(window.windowNumber)", file.path]
            try capture.run()
            capture.waitUntilExit()
            if !FileManager.default.fileExists(atPath: file.path) {
                let png = try XCTUnwrap(bitmap.representation(using: .png, properties: [:]))
                try png.write(to: file)
            }
        }
    }
}
