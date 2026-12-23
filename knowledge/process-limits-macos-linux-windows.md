---
question: "How can a Rust program run an untrusted native child process with a wall-clock time limit, a memory limit and no network access on Linux (rlimits, cgroups v2, namespaces or seccomp without root), macOS ARM64 (setrlimit, sandbox-exec) and Windows x86_64 (Job Objects), and which of these limits does each OS enforce? Give at most 10 facts, each with one short quote (one sentence) copied exactly from its source page."
asked_by: the intake review (D-40 (Q-19) and NFR-02: generated artifacts run in child processes with time and memory limits and no network; D-64 for Windows; F-10.)
researched: 2026-12-23
kind: research
---
# Sandboxing an untrusted native child process from Rust: time, memory and network limits on Linux, macOS ARM64 and Windows x86_64

Linux: RLIMIT_AS caps virtual memory per process, and RLIMIT_CPU counts CPU seconds, not wall-clock time. An unprivileged process can create a user namespace and, inside it, a network namespace for no network. seccomp filters need no_new_privs and no root. cgroup v2 memory.max is a hard limit, but it needs a delegated cgroup (kernel doc, not quoted here). macOS: the man page I read lists no RLIMIT_AS; its RLIMIT_RSS is a soft preference, not a hard cap. sandbox-exec is deprecated in favour of App Sandbox. Windows: Job Objects limit committed memory (JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOB_OBJECT_LIMIT_JOB_MEMORY). Their time limits count user-mode CPU time (page last updated 2022-08-23), not wall-clock time. AppContainer controls network access, not Job Objects. Not found: an OS-enforced wall-clock limit on any of the three. The host has to run its own timer and kill the child (cgroup.kill on Linux, TerminateJobObject on Windows, kill on macOS). That is my conclusion from the pages, not a quoted fact. Not found: the sandbox-exec profile syntax that denies network. Not found: a Microsoft page on starting a child inside an AppContainer from Rust. Dropped to stay at 10 facts: cgroup delegation and cgroup.kill (both in the kernel cgroup-v2 doc), the Windows job time-limit flags, and the Job Object KILL_ON_JOB_CLOSE flag.

## Facts

- Linux: RLIMIT_AS limits the process's virtual address space (per process, inherited by children). (version Linux man-pages 6.20, 2026-12-23)
  > This is the maximum size of the process's virtual memory (address space).
  Source: https://man7.org/linux/man-pages/man2/setrlimit.2.html

- Linux: RLIMIT_CPU counts CPU seconds, not wall-clock time, so it cannot enforce a wall-clock limit. (version Linux man-pages 6.20, 2026-12-23)
  > This is a limit, in seconds, on the amount of CPU time that the process can consume.
  Source: https://man7.org/linux/man-pages/man2/setrlimit.2.html

- Linux: an unprivileged process can create a user namespace (since Linux 3.8); other namespace types need CAP_SYS_ADMIN, which the process holds inside its own new user namespace. (version Linux man-pages 6.20, 2026-12-23)
  > Since Linux 3.8, unprivileged processes can create user namespaces, and the other types of namespaces can be created with just the CAP_SYS_ADMIN capability in the caller's user namespace.
  Source: https://man7.org/linux/man-pages/man7/user_namespaces.7.html

- Linux: a network namespace gives the child its own network stack without the host's devices; it needs a kernel built with CONFIG_NET_NS. (version Linux man-pages 6.20, 2026-12-23)
  > Use of network namespaces requires a kernel that is configured with the CONFIG_NET_NS option.
  Source: https://man7.org/linux/man-pages/man7/network_namespaces.7.html

- Linux: an unprivileged thread can install a seccomp filter if it first sets the no_new_privs bit with prctl(PR_SET_NO_NEW_PRIVS, 1). (version Linux man-pages 6.20, 2026-12-23)
  > In order to use the SECCOMP_SET_MODE_FILTER operation, either the calling thread must have the CAP_SYS_ADMIN capability in its user namespace, or the thread must already have the no_new_privs bit set.
  Source: https://man7.org/linux/man-pages/man2/seccomp.2.html

- Linux cgroup v2: memory.max is a hard memory limit; reaching it invokes the OOM killer on the cgroup. Source is a third-party (Facebook) page, because the kernel cgroup-v2 page was cut off before the memory section. (version Linux cgroup v2, 2026-12-23)
  > If a cgroup's memory usage reaches this limit and can't be reduced, the system OOM killer is invoked on the cgroup.
  Source: https://facebookmicrosites.github.io/cgroup2/docs/memory-controller.html

- macOS: sandbox-exec is deprecated; Apple names App Sandbox as the replacement. (version macOS sandbox-exec(1), dated 2017-03-09, 2017-03-09)
  > Developers who wish to sandbox an app should instead adopt the App Sandbox feature described in the App Sandbox Design Guide.
  Source: https://keith.github.io/xcode-man-pages/sandbox-exec.1.html

- macOS: setrlimit's memory limit is RLIMIT_RSS, which only makes the system prefer to take memory from the process under memory pressure. The page's resource list has no RLIMIT_AS. (version macOS getrlimit(2), dated 1993-06-04, 1993-06-04)
  > This imposes a limit on the amount of physical memory to be given to a process; if memory is tight, the system will prefer to take memory from processes that are exceeding their declared resident set size.
  Source: https://keith.github.io/xcode-man-pages/getrlimit.2.html

- Windows: a Job Object can limit per-process committed memory with JOB_OBJECT_LIMIT_PROCESS_MEMORY (it needs JOBOBJECT_EXTENDED_LIMIT_INFORMATION). (version Windows XP and later (winnt.h), 2022-08-23)
  > Causes all processes associated with the job to limit their committed memory.
  Source: https://learn.microsoft.com/en-us/windows/win32/api/winnt/ns-winnt-jobobject_basic_limit_information

- Windows: network access is controlled by AppContainer, not by Job Objects; an AppContainer can be granted Internet, Intranet and server access separately. (version Windows (AppContainer), 2025-07-08)
  > Granular access can be granted for Internet access, Intranet access, and acting as a server.
  Source: https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation

## Terms

- **RLIMIT_RSS**: rlimit for a process's resident set size; on macOS the system only prefers to reclaim memory from processes over it. (https://keith.github.io/xcode-man-pages/getrlimit.2.html)
