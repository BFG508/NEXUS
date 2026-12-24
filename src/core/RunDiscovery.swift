@preconcurrency import Foundation

/// A run directory whose manifest could not be read.
public struct UnreadableRun: Equatable, Sendable {
    public let directory: URL
    public let message: String
}

public struct DiscoveredRuns: Sendable {
    public let runs: [LoadedRun]
    public let unreadable: [UnreadableRun]
}

public enum RunDiscovery {
    public static func discover(in directory: URL) throws -> [LoadedRun] {
        try scan(directory).runs
    }

    /// Load every run of a directory and report the ones that cannot be read.
    public static func scan(_ directory: URL) throws -> DiscoveredRuns {
        let fm = FileManager.default
        let children = try fm.contentsOfDirectory(
            at: directory,
            includingPropertiesForKeys: [.isDirectoryKey],
            options: [.skipsHiddenFiles]
        )
        var runs: [LoadedRun] = []
        var unreadable: [UnreadableRun] = []
        for child in children.sorted(by: { $0.lastPathComponent < $1.lastPathComponent }) {
            let values = try child.resourceValues(forKeys: [.isDirectoryKey])
            guard values.isDirectory == true else { continue }
            let manifest = child.appendingPathComponent("manifest.json")
            guard fm.fileExists(atPath: manifest.path) else { continue }
            do {
                runs.append(try RunLoader.load(child))
            } catch {
                unreadable.append(UnreadableRun(directory: child, message: error.localizedDescription))
            }
        }
        let sorted = runs.sorted {
            if $0.manifest.startedAt != $1.manifest.startedAt {
                return $0.manifest.startedAt > $1.manifest.startedAt
            }
            return $0.manifest.runID < $1.manifest.runID
        }
        return DiscoveredRuns(runs: sorted, unreadable: unreadable)
    }
}
