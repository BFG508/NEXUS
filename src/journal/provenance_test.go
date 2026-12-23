package journal

import (
	"os"
	"os/exec"
	"path/filepath"
	"runtime"
	"testing"
)

func TestHashesMatchKnownVectors(t *testing.T) {
	// Test vectors of FIPS 180-4, and the documented "<sha256>:<seed>" text.
	if got := SHA256([]byte("abc")); got != "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad" {
		t.Fatalf("SHA256 = %s", got)
	}
	if got, want := Fingerprint("abc", -7), SHA256([]byte("abc:-7")); got != want {
		t.Fatalf("Fingerprint = %s, want %s", got, want)
	}
	if Fingerprint("abc", 1) == Fingerprint("abc", 2) || Fingerprint("abc", 1) == Fingerprint("abd", 1) {
		t.Fatal("different runs share a fingerprint")
	}
}

func TestEnvironmentDescribesTheCheckout(t *testing.T) {
	if _, err := exec.LookPath("git"); err != nil {
		t.Skip("git is required")
	}
	directory := t.TempDir()
	// Settings of the user must not change the result.
	t.Setenv("GIT_CONFIG_GLOBAL", os.DevNull)
	t.Setenv("GIT_CEILING_DIRECTORIES", filepath.Dir(directory))
	outside := Environment(directory)
	if outside.GoVersion != runtime.Version() || outside.OS != runtime.GOOS || outside.Arch != runtime.GOARCH {
		t.Fatalf("unexpected runtime: %+v", outside)
	}
	if outside.GitCommit != "" || outside.GitDirty != nil {
		t.Fatalf("a directory without Git has a commit: %+v", outside)
	}
	git := func(arguments ...string) {
		command := exec.Command("git", append([]string{"-c", "user.name=test", "-c", "user.email=test@example.invalid"}, arguments...)...)
		command.Dir = directory
		if output, err := command.CombinedOutput(); err != nil {
			t.Fatalf("git %v: %v\n%s", arguments, err, output)
		}
	}
	git("init", "--quiet")
	git("commit", "--quiet", "--allow-empty", "--message", "first")
	clean := Environment(directory)
	if len(clean.GitCommit) != 40 || clean.GitDirty == nil || *clean.GitDirty {
		t.Fatalf("unexpected clean checkout: %+v", clean)
	}
	if err := os.WriteFile(filepath.Join(directory, "new"), nil, 0o644); err != nil {
		t.Fatal(err)
	}
	if dirty := Environment(directory); dirty.GitDirty == nil || !*dirty.GitDirty {
		t.Fatalf("a new file was not reported: %+v", dirty)
	}
}
