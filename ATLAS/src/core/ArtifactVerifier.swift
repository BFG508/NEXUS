@preconcurrency import Foundation

public enum ArtifactVerificationStatus: String, Sendable {
    case verified
    case missing
    case sizeMismatch = "size_mismatch"
    case hashMismatch = "hash_mismatch"
    case unreadable
}

public struct ArtifactVerification: Sendable, Identifiable {
    public var id: String { "\(step):\(artifact.path)" }

    public let step: String
    public let artifact: ArtifactRecord
    public let resolvedURL: URL?
    public let status: ArtifactVerificationStatus
    public let actualSizeBytes: Int64?
    public let actualSHA256: String?
    public let message: String?
}

public enum ArtifactVerifier {
    public static func verifyAll(in run: LoadedRun) -> [ArtifactVerification] {
        // HERMES writes the telemetry at the top of the run directory.
        let recordedRun = URL(fileURLWithPath: run.manifest.telemetryPath).deletingLastPathComponent()
        return run.manifest.steps.flatMap { step in
            step.artifacts.map {
                verify($0, step: step.name, runDirectory: run.runDirectory, recordedRunDirectory: recordedRun)
            }
        }.sorted {
            if $0.step != $1.step { return $0.step < $1.step }
            return $0.artifact.path < $1.artifact.path
        }
    }

    /// Find the file that an artifact record describes.
    ///
    /// The inspected run always wins. When the record points inside the run that
    /// HERMES wrote (`recordedRunDirectory`), only the matching file of
    /// `runDirectory` counts: another copy of the run on the same disk says
    /// nothing about this one. Artifacts outside the run keep their own path.
    public static func resolve(
        _ artifact: ArtifactRecord,
        runDirectory: URL,
        recordedRunDirectory: URL? = nil
    ) -> URL? {
        let fm = FileManager.default
        let recorded = URL(fileURLWithPath: artifact.path).standardizedFileURL
        let components = recorded.pathComponents

        func local(_ suffix: ArraySlice<String>) -> URL? {
            let candidate = suffix.reduce(runDirectory) { $0.appendingPathComponent($1) }
            return fm.fileExists(atPath: candidate.path) ? candidate : nil
        }

        if let recordedRunDirectory {
            let prefix = recordedRunDirectory.standardizedFileURL.pathComponents
            if components.count > prefix.count, Array(components.prefix(prefix.count)) == prefix {
                return local(components[prefix.count...])
            }
        } else if let index = components.lastIndex(of: "artifacts"), index + 1 < components.count,
                  let found = local(components[index...]) {
            return found
        }
        return fm.fileExists(atPath: recorded.path) ? recorded : nil
    }

    public static func verify(
        _ artifact: ArtifactRecord,
        step: String,
        runDirectory: URL,
        recordedRunDirectory: URL? = nil
    ) -> ArtifactVerification {
        guard let url = resolve(
            artifact, runDirectory: runDirectory, recordedRunDirectory: recordedRunDirectory
        ) else {
            return ArtifactVerification(
                step: step, artifact: artifact, resolvedURL: nil, status: .missing,
                actualSizeBytes: nil, actualSHA256: nil, message: "artifact file not found"
            )
        }
        do {
            let attrs = try FileManager.default.attributesOfItem(atPath: url.path)
            let size = (attrs[.size] as? NSNumber)?.int64Value
            guard size == artifact.sizeBytes else {
                return ArtifactVerification(
                    step: step, artifact: artifact, resolvedURL: url, status: .sizeMismatch,
                    actualSizeBytes: size, actualSHA256: nil,
                    message: "expected \(artifact.sizeBytes) bytes, got \(size ?? -1)"
                )
            }
            let hash = try SHA256.hexDigest(fileAt: url)
            guard hash.caseInsensitiveCompare(artifact.sha256) == .orderedSame else {
                return ArtifactVerification(
                    step: step, artifact: artifact, resolvedURL: url, status: .hashMismatch,
                    actualSizeBytes: size, actualSHA256: hash, message: "SHA-256 mismatch"
                )
            }
            return ArtifactVerification(
                step: step, artifact: artifact, resolvedURL: url, status: .verified,
                actualSizeBytes: size, actualSHA256: hash, message: nil
            )
        } catch {
            return ArtifactVerification(
                step: step, artifact: artifact, resolvedURL: url, status: .unreadable,
                actualSizeBytes: nil, actualSHA256: nil, message: error.localizedDescription
            )
        }
    }
}
