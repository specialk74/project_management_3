---
paths:
  - "src/git_autosync.rs"
  - "src/sync_merge.rs"
---

# Git auto-sync

Every save goes through `PjmApp::save_to_disk` (manual `Action::Save` + autosave) or,
on exit-save, an explicit blocking call. If the data file's folder is inside a git
work tree **and the `.ron` is already tracked** (`git ls-files` non-empty), the module
runs `git add -- <file>` → `git commit` (only the `.ron`; skips if nothing changed) →
`git push`. An **untracked** `.ron` is left alone — the program never `git add`s a file
the user hasn't chosen to track. It is **best-effort**: not a repo / untracked file /
no remote / offline never blocks or breaks the on-disk save. A **real failure**
(`add` non eseguibile, `push` fallito) goes through `report`, which logs to stderr
**and** parks the message in `static LAST_ERROR: Mutex<Option<String>>`; the UI drains
it with `take_error()` once per frame (`PjmApp::poll_background_errors`) and turns it
into an error toast — the thread can't touch `UiState` itself.
`commit_and_push` runs on a background thread (single-flight via an `AtomicBool`, so
autosaves can't pile up); `commit_and_push_blocking` runs inline and is used on exit
so the push finishes before the process ends. `GIT_TERMINAL_PROMPT=0` prevents git
from hanging on a credentials prompt. Only the `.ron` is staged — the `.bakN` files
are never committed.
