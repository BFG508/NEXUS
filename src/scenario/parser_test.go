package scenario

import (
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

func TestYAMLSubset(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "scenario.yaml")
	text := `version: 1
name: test
seed: 42
working_directory: .
steps:
  first:
    command: sh
    args:
      - -c
      - echo hello
    depends_on: []
    timeout_seconds: 3
    env:
      MODE: test
    artifacts:
      - ${STEP_ARTIFACT_DIR}/out.txt
`
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	value, _, err := Load(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := Validate(value); err != nil {
		t.Fatal(err)
	}
	if value.Name != "test" || value.Seed != 42 {
		t.Fatalf("unexpected scenario: %#v", value)
	}
	step := value.Steps["first"]
	if len(step.Args) != 2 || step.Env["MODE"] != "test" || len(step.Artifacts) != 1 {
		t.Fatalf("unexpected step: %#v", step)
	}
}

func TestExpandRejectsUnknown(t *testing.T) {
	_, err := Expand("${DOES_NOT_EXIST_HERMES_TEST}", nil)
	if err == nil {
		t.Fatal("expected unknown-variable error")
	}
}

func loadText(t *testing.T, name, text string) (Scenario, error) {
	t.Helper()
	path := filepath.Join(t.TempDir(), name)
	if err := os.WriteFile(path, []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	value, _, err := Load(path)
	if err != nil {
		return value, err
	}
	return value, Validate(value)
}

func TestInlineListKeepsQuotedCommas(t *testing.T) {
	value, err := loadText(t, "s.yaml", `version: 1
name: list
steps:
  a:
    command: sh
    args: ["a,b", 'c, d', it's, "e\",f"]
`)
	if err != nil {
		t.Fatal(err)
	}
	want := []string{"a,b", "c, d", "it's", `e",f`}
	if got := value.Steps["a"].Args; !reflect.DeepEqual(got, want) {
		t.Fatalf("got %q, want %q", got, want)
	}
}

func TestHashInsideAWordIsNotAComment(t *testing.T) {
	value, err := loadText(t, "s.yaml", `version: 1
name: a#b # comment
steps:
  a:
    command: sh
`)
	if err != nil || value.Name != "a#b" {
		t.Fatalf("got %q, %v", value.Name, err)
	}
}

func TestAmbiguousScenariosAreRejected(t *testing.T) {
	yaml := "version: 1\nname: x\nsteps:\n  a:\n    command: sh\n"
	for name, item := range map[string][2]string{
		"unknown JSON field":  {"s.json", `{"version":1,"name":"x","steps":{"a":{"command":"sh","timeout":5}}}`},
		"repeated JSON step":  {"s.json", `{"version":1,"name":"x","steps":{"a":{"command":"sh"},"a":{"command":"ls"}}}`},
		"trailing JSON":       {"s.json", `{"version":1,"name":"x","steps":{"a":{"command":"sh"}}} {}`},
		"parent step name":    {"s.json", `{"version":1,"name":"x","steps":{"..":{"command":"sh"}}}`},
		"repeated YAML key":   {"s.yaml", "name: y\n" + yaml},
		"repeated property":   {"s.yaml", yaml + "    command: ls\n"},
		"repeated variable":   {"s.yaml", yaml + "    env:\n      A: 1\n      A: 2\n"},
		"unterminated quotes": {"s.yaml", yaml + "    args: [\"a]\n"},
	} {
		t.Run(name, func(t *testing.T) {
			if _, err := loadText(t, item[0], item[1]); err == nil {
				t.Fatal("expected an error")
			}
		})
	}
}
