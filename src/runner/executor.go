package runner

import (
	"context"
	"os"
	"os/exec"
	"time"
)

// Request describes one local process execution.
type Request struct {
	Command   string
	Args      []string
	Directory string
	Env       map[string]string
	Timeout   time.Duration
	Stdout    *os.File
	Stderr    *os.File
}

// Result captures observable process completion information.
type Result struct {
	// Started is false when the process never ran, so there is no exit code.
	Started  bool
	ExitCode int
	TimedOut bool
	// Canceled is true when the parent context ended the process.
	Canceled bool
	Err      error
}

// terminationGrace is the time a process tree has to stop after the first signal.
const terminationGrace = 2 * time.Second

// execute runs one local process with an optional timeout. When the timeout or
// the parent context expires, it stops the whole process tree.
func execute(parent context.Context, request Request) Result {
	if err := parent.Err(); err != nil {
		return Result{Canceled: true, Err: err}
	}
	cmd := exec.Command(request.Command, request.Args...)
	cmd.Dir = request.Directory
	cmd.Stdout = request.Stdout
	cmd.Stderr = request.Stderr
	cmd.Env = mergedEnvironment(request.Env)
	isolate(cmd)
	if err := cmd.Start(); err != nil {
		return Result{Err: err}
	}

	done := make(chan error, 1)
	go func() { done <- cmd.Wait() }()
	var expired <-chan time.Time
	if request.Timeout > 0 {
		timer := time.NewTimer(request.Timeout)
		defer timer.Stop()
		expired = timer.C
	}

	result := Result{Started: true}
	select {
	case result.Err = <-done:
	case <-expired:
		result.TimedOut = true
		stop(cmd, done)
		result.Err = context.DeadlineExceeded
	case <-parent.Done():
		result.Canceled = true
		stop(cmd, done)
		result.Err = parent.Err()
	}
	result.ExitCode = cmd.ProcessState.ExitCode()
	return result
}

// stop asks the process tree to end and kills what remains after the grace period.
func stop(cmd *exec.Cmd, done <-chan error) {
	interruptTree(cmd)
	select {
	case <-done:
		// The leader has ended. Its children may still be running.
		killTree(cmd)
	case <-time.After(terminationGrace):
		killTree(cmd)
		<-done
	}
}

func mergedEnvironment(overrides map[string]string) []string {
	env := os.Environ()
	index := make(map[string]int, len(env))
	for i, item := range env {
		for j := 0; j < len(item); j++ {
			if item[j] == '=' {
				index[item[:j]] = i
				break
			}
		}
	}
	for key, value := range overrides {
		entry := key + "=" + value
		if i, ok := index[key]; ok {
			env[i] = entry
		} else {
			env = append(env, entry)
		}
	}
	return env
}
