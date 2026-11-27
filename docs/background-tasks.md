# BackgroundTasks

Show the host's running and failed jobs in a keyed list. A running task has
a percentage or indeterminate progress. A failed task shows the host's
error. Cancel and Retry emit typed requests.

```rust
use dutchy_egui::{BackgroundTask, BackgroundTaskRequest, BackgroundTaskStatus, BackgroundTasks};

let tasks = [
    BackgroundTask::new(10, "Export archive", BackgroundTaskStatus::Running(Some(37.0))),
    BackgroundTask::new(11, "Build preview", BackgroundTaskStatus::Running(None)),
];
for request in BackgroundTasks::new("exports", &tasks).show(ui).requests {
    match request {
        BackgroundTaskRequest::Cancel(key) => cancel_job(key),
        BackgroundTaskRequest::Retry(key) => retry_job(key),
        _ => {}
    }
}
```

The host owns execution, ordering, retry policy, and history. Use unique
keys that survive reordering and status changes. Disable an action with
`.action_enabled(false)` or disable the whole list with `.enabled(false)`.
When handling an action removes the focused task, focus moves to a surviving
action or to the optional `.empty_focus(...)` target. Keep rendering the
list with an empty slice for that transition.

## Limits

- A task is running or failed. Queued, paused and completed states belong to
  the host, for example in an [Activity](activity.md) feed.
- The Cancel and Retry labels, the "Failed" line and the progress names are
  fixed English text.
- Rows stop growing at 640 points and stack the action below the text in
  narrow panes.

Use an enclosing scroll area for long queues. The Export workspace in
Showcase simulates preparation, progress, failure, retry, and completion.
StatusBar shows job counts and Activity presents recent completed exports.
