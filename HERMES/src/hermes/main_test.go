package main

import (
	"bytes"
	"errors"
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"strings"
	"testing"

	"github.com/BFG508/NEXUS/HERMES/src/runner"
)

// The test binary becomes hermes when this variable is set.
const asHermes = "HERMES_TEST_MAIN"

func TestMain(m *testing.M) {
	if os.Getenv(asHermes) != "" {
		main()
		return
	}
	os.Exit(m.Run())
}

func hermes(t *testing.T, args ...string) (stdout, stderr string, code int) {
	t.Helper()
	command := exec.Command(os.Args[0], args...)
	command.Env = append(os.Environ(), asHermes+"=1")
	var out, problems bytes.Buffer
	command.Stdout, command.Stderr = &out, &problems
	err := command.Run()
	var exit *exec.ExitError
	if err != nil && !errors.As(err, &exit) {
		t.Fatal(err)
	}
	return out.String(), problems.String(), command.ProcessState.ExitCode()
}

func scenarioFile(t *testing.T, script string) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "scenario.yaml")
	text := "version: 1\nname: cli\nseed: 7\nsteps:\n  second:\n    command: sh\n    depends_on: [first]\n    args: [-c, 'true']\n" +
		"  first:\n    command: sh\n    args:\n      - -c\n      - '" + script + "'\n"
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

func TestExitCodes(t *testing.T) {
	valid := scenarioFile(t, "true")
	for _, tc := range []struct {
		args []string
		code int
	}{
		{nil, 2},
		{[]string{"launch"}, 2},
		{[]string{"validate"}, 2},
		{[]string{"validate", valid, valid}, 2},
		{[]string{"run", "--unknown", valid}, 2},
		{[]string{"run", "--seed", "1.5", valid}, 2},
		{[]string{"validate", "missing.yaml"}, 1},
		{[]string{"inspect", "missing"}, 1},
		{[]string{"run", "--run-id", "../out", "--runs-dir", t.TempDir(), valid}, 1},
		{[]string{"help"}, 0},
		{[]string{"run", "-h"}, 0},
		{[]string{"validate", valid}, 0},
	} {
		if _, stderr, code := hermes(t, tc.args...); code != tc.code {
			t.Errorf("hermes %v: exit %d, expected %d\n%s", tc.args, code, tc.code, stderr)
		}
	}
}

func TestVersionAndPlan(t *testing.T) {
	if out, _, _ := hermes(t, "version"); strings.TrimSpace(out) != runner.Version {
		t.Errorf("unexpected version %q", out)
	}
	out, _, _ := hermes(t, "plan", scenarioFile(t, "true"))
	if out != "Scenario: cli\n1. first\n2. second\n" {
		t.Errorf("unexpected plan %q", out)
	}
}

func TestRunAndInspect(t *testing.T) {
	if runtime.GOOS == "windows" {
		t.Skip("needs a POSIX shell")
	}
	runs := t.TempDir()
	_, stderr, code := hermes(t, "run", "--runs-dir", runs, "--run-id", "good", "--seed", "-9", scenarioFile(t, "true"))
	if code != 0 {
		t.Fatal(stderr)
	}
	out, _, code := hermes(t, "inspect", filepath.Join(runs, "good"))
	if code != 0 || !strings.Contains(out, "seed: -9\n") || !strings.Contains(out, "status: succeeded\n") {
		t.Errorf("unexpected inspection:\n%s", out)
	}
	if _, stderr, code = hermes(t, "run", "--runs-dir", runs, "--run-id", "good", scenarioFile(t, "true")); code != 1 || !strings.Contains(stderr, "already exists") {
		t.Errorf("an existing run was replaced: %d %s", code, stderr)
	}

	// A failed run also leaves a manifest to inspect.
	if _, _, code = hermes(t, "run", "--runs-dir", runs, "--run-id", "bad", scenarioFile(t, "exit 3")); code != 1 {
		t.Errorf("a failed run exits with %d", code)
	}
	out, _, code = hermes(t, "inspect", filepath.Join(runs, "bad"))
	if code != 0 || !strings.Contains(out, "status: failed\n") || !strings.Contains(out, "blocked") {
		t.Errorf("unexpected inspection:\n%s", out)
	}
}
