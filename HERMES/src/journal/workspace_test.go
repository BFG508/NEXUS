package journal

import (
	"os"
	"path/filepath"
	"testing"
)

func TestLayoutIsCreatedOnce(t *testing.T) {
	runs := filepath.Join(t.TempDir(), "new", "runs")
	layout, err := CreateLayout(runs, "one")
	if err != nil {
		t.Fatal(err)
	}
	want := Layout{
		RunDir:        filepath.Join(runs, "one"),
		LogsDir:       filepath.Join(runs, "one", "logs"),
		ArtifactsDir:  filepath.Join(runs, "one", "artifacts"),
		ManifestPath:  filepath.Join(runs, "one", "manifest.json"),
		TelemetryPath: filepath.Join(runs, "one", "telemetry.jsonl"),
	}
	if layout != want {
		t.Fatalf("got %+v, want %+v", layout, want)
	}
	for _, path := range []string{layout.LogsDir, layout.ArtifactsDir} {
		if info, err := os.Stat(path); err != nil || !info.IsDir() {
			t.Fatalf("%s is not a directory: %v", path, err)
		}
	}
	// An earlier run is never overwritten.
	if err := os.WriteFile(layout.ManifestPath, []byte("keep"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := CreateLayout(runs, "one"); err == nil {
		t.Fatal("an existing run was accepted")
	}
	if data, _ := os.ReadFile(layout.ManifestPath); string(data) != "keep" {
		t.Fatal("the earlier run changed")
	}
	if _, err := CreateLayout(runs, ""); err == nil {
		t.Fatal("an empty run ID was accepted")
	}
}

func TestLayoutReportsAnImpossibleDirectory(t *testing.T) {
	file := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := CreateLayout(file, "one"); err == nil {
		t.Fatal("a file was accepted as the directory of the runs")
	}
}

// These words are part of hermes.run_manifest.v1.
func TestStatusWordsAreStable(t *testing.T) {
	for status, word := range map[Status]string{
		StatusPending: "pending", StatusRunning: "running", StatusSucceeded: "succeeded",
		StatusFailed: "failed", StatusBlocked: "blocked",
	} {
		if string(status) != word {
			t.Errorf("%s changed to %s", word, status)
		}
	}
}
