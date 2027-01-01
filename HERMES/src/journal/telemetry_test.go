package journal

import (
	"encoding/json"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
)

func TestConcurrentEventsAreWholeLines(t *testing.T) {
	path := filepath.Join(t.TempDir(), "telemetry.jsonl")
	writer, err := OpenTelemetry(path)
	if err != nil {
		t.Fatal(err)
	}
	var group sync.WaitGroup
	for i := 0; i < 20; i++ {
		group.Add(1)
		go func() {
			defer group.Done()
			if err := writer.Emit(Event{RunID: "run", Step: "one", State: "running", Message: "two\nlines"}); err != nil {
				t.Error(err)
			}
		}()
	}
	group.Wait()
	if err := writer.Close(); err != nil {
		t.Fatal(err)
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	lines := strings.Split(strings.TrimSuffix(string(data), "\n"), "\n")
	if len(lines) != 20 {
		t.Fatalf("expected 20 lines, got %d", len(lines))
	}
	for _, line := range lines {
		var event Event
		if err := json.Unmarshal([]byte(line), &event); err != nil {
			t.Fatal(err)
		}
		if event.Timestamp.IsZero() || event.Message != "two\nlines" {
			t.Fatalf("unexpected event: %+v", event)
		}
	}
}

func TestOpeningAgainKeepsTheEvents(t *testing.T) {
	path := filepath.Join(t.TempDir(), "telemetry.jsonl")
	for i := 0; i < 2; i++ {
		writer, err := OpenTelemetry(path)
		if err != nil {
			t.Fatal(err)
		}
		if err := writer.Emit(Event{RunID: "run", State: "running"}); err != nil {
			t.Fatal(err)
		}
		if err := writer.Close(); err != nil {
			t.Fatal(err)
		}
	}
	data, _ := os.ReadFile(path)
	if count := strings.Count(string(data), "\n"); count != 2 {
		t.Fatalf("expected 2 events, got %d", count)
	}
}
