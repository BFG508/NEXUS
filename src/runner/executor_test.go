package runner

import (
	"context"
	"os"
	"path/filepath"
	"runtime"
	"testing"
	"time"
)

func TestRunCapturesExitCode(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("shell fixture is Unix-specific")
	}
	dir := t.TempDir()
	stdout, err := os.Create(filepath.Join(dir, "stdout"))
	if err != nil {
		t.Fatal(err)
	}
	defer stdout.Close()
	stderr, err := os.Create(filepath.Join(dir, "stderr"))
	if err != nil {
		t.Fatal(err)
	}
	defer stderr.Close()

	result := execute(context.Background(), Request{
		Command: "sh", Args: []string{"-c", "printf ok"}, Directory: dir,
		Timeout: time.Second, Stdout: stdout, Stderr: stderr,
	})
	if result.Err != nil || result.ExitCode != 0 || result.TimedOut {
		t.Fatalf("unexpected result: %#v", result)
	}
}

func TestTimeout(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("shell fixture is Unix-specific")
	}
	dir := t.TempDir()
	stdout, _ := os.Create(filepath.Join(dir, "stdout"))
	defer stdout.Close()
	stderr, _ := os.Create(filepath.Join(dir, "stderr"))
	defer stderr.Close()

	result := execute(context.Background(), Request{
		Command: "sh", Args: []string{"-c", "sleep 2"}, Directory: dir,
		Timeout: 50 * time.Millisecond, Stdout: stdout, Stderr: stderr,
	})
	if !result.TimedOut {
		t.Fatalf("expected timeout, got %#v", result)
	}
}

// The child used to survive the timeout and write its file afterwards.
func TestTimeoutStopsTheProcessTree(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("shell fixture is Unix-specific")
	}
	dir := t.TempDir()
	output, err := os.Create(filepath.Join(dir, "output"))
	if err != nil {
		t.Fatal(err)
	}
	defer output.Close()
	result := execute(context.Background(), Request{
		Command: "sh", Args: []string{"-c", "(sleep 1; touch survived) & wait"}, Directory: dir,
		Timeout: 100 * time.Millisecond, Stdout: output, Stderr: output,
	})
	if !result.TimedOut || !result.Started {
		t.Fatalf("expected timeout, got %#v", result)
	}
	time.Sleep(1300 * time.Millisecond)
	if _, err := os.Stat(filepath.Join(dir, "survived")); !os.IsNotExist(err) {
		t.Fatalf("the child process outlived the timeout: %v", err)
	}
}

func TestMissingCommandNeverStarts(t *testing.T) {
	result := execute(context.Background(), Request{Command: "hermes-missing-command", Directory: t.TempDir()})
	if result.Err == nil || result.Started {
		t.Fatalf("unexpected result: %#v", result)
	}
}
