//go:build !unix

package executor

import (
	"os/exec"
	"runtime"
	"strconv"
)

func isolate(*exec.Cmd) {}

func interruptTree(cmd *exec.Cmd) { killTree(cmd) }

func killTree(cmd *exec.Cmd) {
	if runtime.GOOS == "windows" {
		_ = exec.Command("taskkill", "/T", "/F", "/PID", strconv.Itoa(cmd.Process.Pid)).Run()
	}
	_ = cmd.Process.Kill()
}
