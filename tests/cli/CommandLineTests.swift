import Foundation
import XCTest

/// Run the built `atlas` program, as another program or a script would.
final class CommandLineTests: XCTestCase {
    private var root = URL(fileURLWithPath: "/")

    private struct Output {
        let text: String
        let problems: String
        let code: Int32
    }

    override func setUpWithError() throws {
        root = FileManager.default.temporaryDirectory.appendingPathComponent("atlas-cli-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
    }

    override func tearDownWithError() throws {
        try FileManager.default.removeItem(at: root)
    }

    private var program: URL {
        #if os(macOS)
        let products = Bundle(for: CommandLineTests.self).bundleURL.deletingLastPathComponent()
        #else
        let products = Bundle.main.bundleURL
        #endif
        return products.appendingPathComponent("atlas")
    }

    private func atlas(_ arguments: String...) throws -> Output {
        let process = Process()
        let output = Pipe(), problems = Pipe()
        process.executableURL = program
        process.arguments = arguments
        process.standardOutput = output
        process.standardError = problems
        try process.run()
        let text = output.fileHandleForReading.readDataToEndOfFile()
        let errors = problems.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        return Output(
            text: String(decoding: text, as: UTF8.self),
            problems: String(decoding: errors, as: UTF8.self),
            code: process.terminationStatus
        )
    }

    /// Write a run with one artifact that contains "abc".
    private func writeRun(_ name: String, schema: String = "hermes.run_manifest.v1", status: String = "succeeded") throws -> String {
        let directory = root.appendingPathComponent(name)
        let artifacts = directory.appendingPathComponent("artifacts/one")
        try FileManager.default.createDirectory(at: artifacts, withIntermediateDirectories: true)
        let artifact = artifacts.appendingPathComponent("abc.txt")
        try Data("abc".utf8).write(to: artifact)
        let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        let manifest = """
        {
          "schema": "\(schema)", "hermes_version": "1.4.0", "run_id": "\(name)",
          "run_fingerprint": "\(digest)", "status": "\(status)", "field_of_a_later_release": [1],
          "scenario": {"name": "demo", "path": "/demo.yaml", "sha256": "\(digest)", "seed": -9},
          "working_directory": "/", "runtime": {"go_version": "go1.22", "os": "linux", "arch": "amd64"},
          "started_at": "2026-09-09T12:00:00Z", "finished_at": "2026-09-09T12:00:02.5Z",
          "telemetry_path": "\(directory.path)/telemetry.jsonl",
          "steps": [{
            "name": "one", "status": "succeeded", "command": "sh",
            "started_at": "2026-09-09T12:00:00Z", "finished_at": "2026-09-09T12:00:02Z",
            "duration_ms": 2000, "exit_code": 0,
            "artifacts": [{"path": "\(artifact.path)", "size_bytes": 3, "sha256": "\(digest)"}]
          }]
        }
        """
        try Data(manifest.utf8).write(to: directory.appendingPathComponent("manifest.json"))
        return directory.path
    }

    func testVersionIsTheOneOfTheProject() throws {
        let file = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("../../VERSION")
        let version = try String(contentsOf: file, encoding: .utf8)
        XCTAssertEqual(try atlas("version").text, version)
    }

    func testWrongCommandLinesExitWithTwo() throws {
        for arguments in [[], ["open"], ["validate"], ["validate", "a", "b"], ["artifacts", "--verify"], ["discover"]] {
            let process = Process()
            process.executableURL = program
            process.arguments = arguments
            process.standardOutput = Pipe()
            process.standardError = Pipe()
            try process.run()
            process.waitUntilExit()
            XCTAssertEqual(process.terminationStatus, 2, "atlas \(arguments)")
        }
        XCTAssertEqual(try atlas("help").code, 0)
    }

    func testReadsARunOfALaterMinorRelease() throws {
        let run = try writeRun("good")
        for path in [run, run + "/manifest.json"] {
            XCTAssertEqual(try atlas("validate", path).text, "[OK] good: hermes.run_manifest.v1, 1 steps\n")
        }
        let summary = try atlas("inspect", run)
        XCTAssertEqual(summary.code, 0)
        XCTAssertTrue(summary.text.contains("seed: -9\n"), summary.text)
        XCTAssertTrue(summary.text.contains("2000 ms"), summary.text)
        let timeline = try atlas("timeline", run).text.split(separator: "\n")
        XCTAssertEqual(timeline.count, 4)
        XCTAssertTrue(timeline.last?.contains("good") ?? false)
    }

    func testRejectsInvalidRuns() throws {
        XCTAssertEqual(try atlas("validate", writeRun("later", schema: "hermes.run_manifest.v2")).code, 1)
        XCTAssertEqual(try atlas("inspect", writeRun("contradiction", status: "failed")).code, 1)
        let missing = try atlas("inspect", root.path + "/missing")
        XCTAssertEqual(missing.code, 1)
        XCTAssertEqual(missing.text, "")
        XCTAssertTrue(missing.problems.hasPrefix("ATLAS: "))
    }

    func testVerifiesArtifacts() throws {
        let run = try writeRun("good")
        let intact = try atlas("artifacts", "--verify", run)
        XCTAssertEqual(intact.code, 0)
        XCTAssertTrue(intact.text.hasPrefix("verified\tone\t"), intact.text)
        try Data("abd".utf8).write(to: URL(fileURLWithPath: run + "/artifacts/one/abc.txt"))
        XCTAssertEqual(try atlas("artifacts", "--verify", run).code, 1)
        // Listing does not read the file.
        XCTAssertEqual(try atlas("artifacts", run).code, 0)
    }

    func testDiscoverReportsUnreadableRuns() throws {
        _ = try writeRun("good")
        XCTAssertTrue(try atlas("discover", root.path).text.hasSuffix("runs: 1\n"))
        let broken = root.appendingPathComponent("broken")
        try FileManager.default.createDirectory(at: broken, withIntermediateDirectories: true)
        try Data("{".utf8).write(to: broken.appendingPathComponent("manifest.json"))
        let output = try atlas("discover", root.path)
        XCTAssertEqual(output.code, 1)
        XCTAssertTrue(output.text.hasSuffix("runs: 1\n"))
        XCTAssertTrue(output.problems.contains("broken"))
    }
}
