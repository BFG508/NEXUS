package journal

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"io"
	"os"
	"path/filepath"
)

// Artifact is persisted in the HERMES run manifest for one declared artifact.
type Artifact struct {
	Path   string `json:"path"`
	Size   int64  `json:"size_bytes"`
	SHA256 string `json:"sha256"`
}

// InspectArtifact verifies a regular file and calculates its SHA-256 digest.
func InspectArtifact(path string) (Artifact, error) {
	absolute, err := filepath.Abs(path)
	if err != nil {
		return Artifact{}, err
	}
	info, err := os.Stat(absolute)
	if err != nil {
		return Artifact{}, err
	}
	if !info.Mode().IsRegular() {
		return Artifact{}, fmt.Errorf("declared artifact is not a regular file: %s", absolute)
	}
	file, err := os.Open(absolute)
	if err != nil {
		return Artifact{}, err
	}
	defer file.Close()
	hash := sha256.New()
	if _, err := io.Copy(hash, file); err != nil {
		return Artifact{}, err
	}
	return Artifact{
		Path: absolute, Size: info.Size(), SHA256: hex.EncodeToString(hash.Sum(nil)),
	}, nil
}
