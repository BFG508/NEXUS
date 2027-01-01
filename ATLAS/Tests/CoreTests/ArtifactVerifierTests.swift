import XCTest
@testable import ATLASCore

final class ArtifactVerifierTests: XCTestCase {
    func testRelocatedArtifactVerifies() throws {
        let root = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent(UUID().uuidString)
        let artifactDir = root.appendingPathComponent("artifacts/prepare", isDirectory: true)
        try FileManager.default.createDirectory(at: artifactDir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }

        let file = artifactDir.appendingPathComponent("value.txt")
        let data = Data("hello\n".utf8)
        try data.write(to: file)
        let record = ArtifactRecord(
            path: "/old/machine/run/artifacts/prepare/value.txt",
            sizeBytes: Int64(data.count),
            sha256: SHA256.hexDigest(data: data)
        )
        let result = ArtifactVerifier.verify(record, step: "prepare", runDirectory: root)
        XCTAssertEqual(result.status, .verified)
        XCTAssertEqual(result.resolvedURL?.standardizedFileURL, file.standardizedFileURL)
    }

    // The original run is still on disk, and the inspected copy has other contents.
    func testInspectedCopyIsVerifiedInsteadOfTheOriginal() throws {
        let root = URL(fileURLWithPath: NSTemporaryDirectory()).appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: root) }
        let original = root.appendingPathComponent("original")
        let copy = root.appendingPathComponent("copy")
        for directory in [original, copy] {
            try FileManager.default.createDirectory(
                at: directory.appendingPathComponent("artifacts/prepare"), withIntermediateDirectories: true
            )
        }
        let relative = "artifacts/prepare/value.txt"
        let data = Data("hello\n".utf8)
        try data.write(to: original.appendingPathComponent(relative))
        let artifact = ArtifactRecord(
            path: original.appendingPathComponent(relative).path,
            sizeBytes: Int64(data.count), sha256: SHA256.hexDigest(data: data)
        )
        let step = StepRecord(name: "prepare", status: .succeeded, artifacts: [artifact])
        let base = fixtureManifest(steps: [step])
        let manifest = RunManifest(
            schema: base.schema, hermesVersion: base.hermesVersion, runID: base.runID,
            runFingerprint: base.runFingerprint, status: base.status, scenario: base.scenario,
            workingDirectory: base.workingDirectory, runtime: base.runtime, startedAt: base.startedAt,
            finishedAt: base.finishedAt,
            telemetryPath: original.appendingPathComponent("telemetry.jsonl").path, steps: base.steps
        )
        let run = LoadedRun(
            manifest: manifest, manifestURL: copy.appendingPathComponent("manifest.json"), runDirectory: copy
        )
        XCTAssertEqual(ArtifactVerifier.verifyAll(in: run).map(\.status), [.missing])
        try Data("HELLO\n".utf8).write(to: copy.appendingPathComponent(relative))
        XCTAssertEqual(ArtifactVerifier.verifyAll(in: run).map(\.status), [.hashMismatch])

        try "{}".write(to: original.appendingPathComponent("telemetry.jsonl"), atomically: true, encoding: .utf8)
        XCTAssertNil(TelemetryLoader.resolveTelemetryURL(for: run))
    }

    func testHashMismatchIsReported() throws {
        let root = URL(fileURLWithPath: NSTemporaryDirectory())
            .appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let file = root.appendingPathComponent("value.txt")
        let data = Data("hello".utf8)
        try data.write(to: file)
        let record = ArtifactRecord(path: file.path, sizeBytes: Int64(data.count), sha256: String(repeating: "0", count: 64))
        XCTAssertEqual(ArtifactVerifier.verify(record, step: "x", runDirectory: root).status, .hashMismatch)
    }
}
