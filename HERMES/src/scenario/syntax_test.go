package scenario

import (
	"strings"
	"testing"
)

func TestUnsupportedYAMLIsRejected(t *testing.T) {
	const head = "version: 1\nname: demo\nsteps:\n  one:\n"
	for name, text := range map[string]string{
		"block scalar":        head + "    command: |\n",
		"anchor":              head + "    command: &run sh\n",
		"alias in a list":     head + "    command: sh\n    args:\n      - *run\n",
		"flow map in env":     head + "    command: sh\n    env:\n      KEY: {a: 1}\n",
		"open double quote":   head + "    command: \"sh\n",
		"open single quote":   head + "    command: 'sh\n",
		"unknown escape":      head + "    command: \"s\\q\"\n",
		"tag in inline list":  head + "    command: sh\n    args: [!x y]\n",
		"quote inside quotes": "version: 1\nname: 'it's'\n",
	} {
		if _, err := parseYAMLSubset([]byte(text)); err == nil || !strings.Contains(err.Error(), "line ") {
			t.Errorf("%s: expected an error with the line, got %v", name, err)
		}
	}
}

func TestQuotedTextKeepsSpecialCharacters(t *testing.T) {
	value, err := parseYAMLSubset([]byte("version: 1\nname: 'it''s'\nsteps:\n  one:\n    command: \"|\"\n    args: ['{a}', \"[b]\", -c]\n"))
	if err != nil {
		t.Fatal(err)
	}
	step := value.Steps["one"]
	if value.Name != "it's" || step.Command != "|" || strings.Join(step.Args, " ") != "{a} [b] -c" {
		t.Fatalf("unexpected values: %q %q %q", value.Name, step.Command, step.Args)
	}
}
