package journal

import (
	"os"
	"path/filepath"
	"testing"
)

func TestInspectRecordsSizeAndDigest(t *testing.T) {
	path := filepath.Join(t.TempDir(), "abc.txt")
	if err := os.WriteFile(path, []byte("abc"), 0o644); err != nil {
		t.Fatal(err)
	}
	record, err := InspectArtifact(path)
	if err != nil {
		t.Fatal(err)
	}
	// Test vector of FIPS 180-4 for the message "abc".
	const digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
	if record.Path != path || record.Size != 3 || record.SHA256 != digest {
		t.Fatalf("unexpected record: %+v", record)
	}
}

func TestInspectRejectsWhatIsNotAFile(t *testing.T) {
	directory := t.TempDir()
	for _, path := range []string{directory, filepath.Join(directory, "missing")} {
		if _, err := InspectArtifact(path); err == nil {
			t.Errorf("%s was accepted", path)
		}
	}
}
