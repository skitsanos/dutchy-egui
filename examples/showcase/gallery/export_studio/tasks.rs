use dutchy_egui::{
    Activity, ActivityItem, BackgroundTask, BackgroundTaskRequest, BackgroundTaskStatus,
    BackgroundTasks, Checkbox, StatusBar, StatusItem, StatusTone, Text, TextColor, tokens::space,
};
use egui::{Id, Ui};
use std::{collections::VecDeque, time::Duration};

const PREPARE_SECONDS: f64 = 1.5;
const RUN_SECONDS: f64 = 8.0;
const HISTORY_LIMIT: usize = 4;

struct Job {
    id: u64,
    title: String,
    started: f64,
    will_fail: bool,
    failed: bool,
}

impl Job {
    fn row(&self, now: f64) -> BackgroundTask<'_, u64> {
        let progress = if now - self.started >= PREPARE_SECONDS {
            Some((now - self.started - PREPARE_SECONDS) * 100.0 / RUN_SECONDS)
        } else {
            None
        };
        let status = if self.failed {
            BackgroundTaskStatus::Failed("The simulated export could not write its preview.".into())
        } else {
            BackgroundTaskStatus::Running(progress)
        };
        BackgroundTask::new(self.id, self.title.as_str(), status)
    }
}

struct Completed {
    id: u64,
    title: String,
    time: String,
}

#[derive(Default)]
pub(super) struct ExportQueue {
    jobs: Vec<Job>,
    completed: VecDeque<Completed>,
    next_id: u64,
    fail_next: bool,
}

impl ExportQueue {
    pub fn enqueue(&mut self, now: f64, ratio: (u16, u16)) {
        self.next_id += 1;
        self.jobs.push(Job {
            id: self.next_id,
            title: format!(
                "Export #{} · Evening skyline ({}:{})",
                self.next_id, ratio.0, ratio.1
            ),
            started: now,
            will_fail: std::mem::take(&mut self.fail_next),
            failed: false,
        });
    }

    pub fn show(&mut self, ui: &mut Ui, opener: Id) {
        let now = ui.input(|i| i.time);
        self.tick(now);
        let running = self.jobs.iter().filter(|job| !job.failed).count();
        if running > 0 {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }
        ui.add(Text::label("Export queue"));
        ui.add(Checkbox::new(
            "fail-next",
            &mut self.fail_next,
            "Simulate next export failure",
        ));
        let status = [
            StatusItem::labeled("running", "Running", running.to_string())
                .tone(StatusTone::Primary),
            StatusItem::labeled("failed", "Failed", (self.jobs.len() - running).to_string()),
        ];
        StatusBar::new("export-status", &status)
            .accessible_name("Export status")
            .show(ui);
        ui.add_space(space::SM);
        if self.jobs.is_empty() {
            ui.add(Text::new("No exports in the queue.").color(TextColor::Muted));
        }
        let tasks = self.jobs.iter().map(|job| job.row(now)).collect::<Vec<_>>();
        let requests = BackgroundTasks::new("jobs", &tasks)
            .accessible_name("Export jobs")
            .empty_focus(opener)
            .show(ui)
            .requests;
        for request in requests {
            self.apply(now, request);
            ui.ctx().request_repaint();
        }
        self.history(ui);
    }

    fn tick(&mut self, now: f64) {
        let complete = &mut self.completed;
        self.jobs.retain_mut(|job| {
            let elapsed = now - job.started;
            if job.will_fail && elapsed >= PREPARE_SECONDS + RUN_SECONDS / 2.0 {
                job.failed = true;
            }
            if job.failed || elapsed < PREPARE_SECONDS + RUN_SECONDS {
                return true;
            }
            complete.push_front(Completed {
                id: job.id,
                title: job.title.clone(),
                time: format!("{now:.0}s into this session"),
            });
            complete.truncate(HISTORY_LIMIT);
            false
        });
    }

    fn apply(&mut self, now: f64, request: BackgroundTaskRequest<u64>) {
        match request {
            BackgroundTaskRequest::Cancel(id) => self.jobs.retain(|job| job.id != id || job.failed),
            BackgroundTaskRequest::Retry(id) => {
                if let Some(job) = self.jobs.iter_mut().find(|job| job.id == id && job.failed) {
                    job.started = now;
                    job.failed = false;
                    job.will_fail = false;
                }
            }
            _ => {}
        }
    }

    fn history(&self, ui: &mut Ui) {
        if self.completed.is_empty() {
            return;
        }
        ui.add_space(space::LG);
        ui.add(Text::label("Completed exports"));
        let entries = self
            .completed
            .iter()
            .map(|job| {
                ActivityItem::new(job.id, job.title.as_str(), job.time.as_str())
                    .tone(StatusTone::Success)
            })
            .collect::<Vec<_>>();
        Activity::new("completed-exports", &entries)
            .accessible_name("Completed exports")
            .show(ui);
    }
}
