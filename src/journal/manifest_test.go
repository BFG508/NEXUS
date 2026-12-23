package journal

import (
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"
)

func sample() RunManifest {
	start := time.Date(2026, 9, 29, 12, 0, 0, 123, time.UTC)
	finish := start.Add(time.Second)
	code := 0
	return RunManifest{
		Schema: Schema, HermesVersion: "1.0.0", RunID: "run", RunFingerprint: "f", Status: StatusSucceeded,
		Scenario: ScenarioRecord{Name: "demo", Path: "/s.yaml", SHA256: "a", Seed: -3}, WorkingDirectory: "/w",
		StartedAt: start, FinishedAt: &finish, TelemetryPath: "/t",
		Steps: []StepRecord{{
			Name: "one", Status: StatusSucceeded, StartedAt: &start, FinishedAt: &finish, DurationMS: 1000,
			ExitCode: &code, Artifacts: []Artifact{{Path: "/a", Size: 3, SHA256: "b"}},
		}},
	}
}

func TestManifestSurvivesARoundTrip(t *testing.T) {
	directory := t.TempDir()
	path := filepath.Join(directory, "manifest.json")
	if err := WriteAtomic(path, sample()); err != nil {
		t.Fatal(err)
	}
	for _, source := range []string{path, directory} {
		loaded, err := Load(source)
		if err != nil {
			t.Fatal(err)
		}
		if !reflect.DeepEqual(loaded, sample()) {
			t.Fatalf("the manifest changed:\n%+v\n%+v", loaded, sample())
		}
	}
	data, _ := os.ReadFile(path)
	// An exit code of zero is information and must be written.
	if !strings.Contains(string(data), `"exit_code": 0`) {
		t.Fatal("exit code 0 is missing")
	}
	entries, _ := os.ReadDir(directory)
	if len(entries) != 1 {
		t.Fatalf("temporary files remain: %v", entries)
	}
}

func TestLoadRejectsOtherDocuments(t *testing.T) {
	directory := t.TempDir()
	for name, text := range map[string]string{
		"schema": `{"schema":"hermes.run_manifest.v2"}`, "none": `{}`, "broken": `{`,
	} {
		path := filepath.Join(directory, name+".json")
		if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
		if _, err := Load(path); err == nil {
			t.Errorf("%s was accepted", name)
		}
	}
	if _, err := Load(filepath.Join(directory, "missing")); err == nil {
		t.Error("a missing path was accepted")
	}
}
