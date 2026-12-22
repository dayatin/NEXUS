//! Bounded priority job scheduler with pause/resume/cancel and event emission.

use crate::policy::ThrottleDecision;
use nexus_domain::{JobState, JobStatus};
use nexus_events::{DomainEvent, EventBus};
use nexus_kernel::{CancelToken, NexusError, NexusErrorCode, NexusResult};
use std::collections::BTreeMap;

/// Diagnostics summary matching Activity / Settings views.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticsSnapshot {
    /// Queued job count.
    pub queued: usize,
    /// Running job count.
    pub running: usize,
    /// Paused job count.
    pub paused: usize,
    /// Completed job count.
    pub completed: usize,
    /// Failed job count.
    pub failed: usize,
    /// Cancelled job count.
    pub cancelled: usize,
    /// Active throttle reason if constrained.
    pub active_throttle_reason: Option<String>,
}

struct ManagedJob {
    status: JobStatus,
    priority: i32,
    seq: u64,
    cancel: CancelToken,
}

/// Bounded in-memory priority job scheduler driving background tasks safely.
pub struct JobScheduler {
    max_queue_len: usize,
    next_seq: u64,
    jobs: BTreeMap<String, ManagedJob>,
    active_throttle_reason: Option<String>,
}

impl JobScheduler {
    /// Create a scheduler rejecting new queued jobs beyond `max_queue_len`.
    pub fn new(max_queue_len: usize) -> Self {
        Self {
            max_queue_len: max_queue_len.max(1),
            next_seq: 1,
            jobs: BTreeMap::new(),
            active_throttle_reason: None,
        }
    }

    /// Submit a new job with priority (higher value runs first).
    pub fn submit(
        &mut self,
        job_id: impl Into<String>,
        kind: impl Into<String>,
        priority: i32,
        total: Option<u64>,
        bus: Option<&dyn EventBus>,
    ) -> NexusResult<CancelToken> {
        let queued_count = self
            .jobs
            .values()
            .filter(|j| j.status.state == JobState::Queued)
            .count();
        if queued_count >= self.max_queue_len {
            return Err(NexusError::new(
                NexusErrorCode::ResourceLimit,
                format!("job queue full (limit {})", self.max_queue_len),
                true,
            ));
        }

        let id = job_id.into();
        if self.jobs.contains_key(&id) {
            return Err(NexusError::new(
                NexusErrorCode::Conflict,
                format!("duplicate job_id '{id}'"),
                false,
            ));
        }

        let token = CancelToken::new();
        let status = JobStatus {
            job_id: id.clone(),
            kind: kind.into(),
            state: JobState::Queued,
            progress: 0.0,
            processed: 0,
            total,
            throttle_reason: self.active_throttle_reason.clone(),
            error: None,
        };
        let seq = self.next_seq;
        self.next_seq = self.next_seq.saturating_add(1);
        self.jobs.insert(
            id,
            ManagedJob {
                status: status.clone(),
                priority,
                seq,
                cancel: token.clone(),
            },
        );
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Ok(token)
    }

    /// Update active throttle reason from policy decision, publishing if changed.
    pub fn apply_policy(&mut self, decision: &ThrottleDecision, bus: Option<&dyn EventBus>) {
        let next = match decision {
            ThrottleDecision::Normal { .. } => None,
            ThrottleDecision::Throttled { reason, .. }
            | ThrottleDecision::Paused { reason, .. } => Some((*reason).to_string()),
        };
        if next != self.active_throttle_reason {
            self.active_throttle_reason = next.clone();
            if let Some(b) = bus {
                b.publish(DomainEvent::ThrottleChanged { reason: next });
            }
        }
    }

    /// Pop the highest-priority queued job allowed by `decision`, marking it `Running`.
    pub fn next_runnable(
        &mut self,
        decision: &ThrottleDecision,
        bus: Option<&dyn EventBus>,
    ) -> Option<(String, CancelToken)> {
        let max_workers = match decision {
            ThrottleDecision::Normal { max_workers }
            | ThrottleDecision::Throttled { max_workers, .. } => *max_workers,
            ThrottleDecision::Paused { .. } => return None,
        };
        let running = self
            .jobs
            .values()
            .filter(|j| j.status.state == JobState::Running)
            .count();
        if running >= max_workers {
            return None;
        }

        let chosen_id = self
            .jobs
            .iter()
            .filter(|(_, j)| j.status.state == JobState::Queued)
            .max_by(|(_, a), (_, b)| a.priority.cmp(&b.priority).then_with(|| b.seq.cmp(&a.seq)))
            .map(|(id, _)| id.clone())?;

        let job = self.jobs.get_mut(&chosen_id)?;
        job.status.state = JobState::Running;
        job.status.throttle_reason = self.active_throttle_reason.clone();
        let status = job.status.clone();
        let token = job.cancel.clone();
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Some((chosen_id, token))
    }

    /// Update progress for an active job.
    pub fn update_progress(
        &mut self,
        job_id: &str,
        processed: u64,
        total: Option<u64>,
        bus: Option<&dyn EventBus>,
    ) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        job.status.processed = processed;
        job.status.total = total;
        job.status.progress = match total {
            Some(t) if t > 0 => (processed as f32 / t as f32).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let status = job.status.clone();
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Ok(())
    }

    /// Transition a job to `Completed`.
    pub fn complete(&mut self, job_id: &str, bus: Option<&dyn EventBus>) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        job.status.state = JobState::Completed;
        job.status.progress = 1.0;
        let status = job.status.clone();
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Ok(())
    }

    /// Transition a job to `Failed` with a structured [`NexusError`].
    pub fn fail(
        &mut self,
        job_id: &str,
        error: NexusError,
        bus: Option<&dyn EventBus>,
    ) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        job.status.state = JobState::Failed;
        job.status.error = Some(error);
        let status = job.status.clone();
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Ok(())
    }

    /// Pause a queued or running job.
    pub fn pause(&mut self, job_id: &str, bus: Option<&dyn EventBus>) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        if matches!(job.status.state, JobState::Queued | JobState::Running) {
            job.status.state = JobState::Paused;
            let status = job.status.clone();
            if let Some(b) = bus {
                b.publish(DomainEvent::JobUpdated { status });
            }
        }
        Ok(())
    }

    /// Resume a paused job back into `Queued`.
    pub fn resume(&mut self, job_id: &str, bus: Option<&dyn EventBus>) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        if job.status.state == JobState::Paused {
            job.status.state = JobState::Queued;
            let status = job.status.clone();
            if let Some(b) = bus {
                b.publish(DomainEvent::JobUpdated { status });
            }
        }
        Ok(())
    }

    /// Cancel a job and trigger its shared [`CancelToken`].
    pub fn cancel(&mut self, job_id: &str, bus: Option<&dyn EventBus>) -> NexusResult<()> {
        let job = self.get_mut_or_err(job_id)?;
        job.cancel.cancel();
        job.status.state = JobState::Cancelled;
        let status = job.status.clone();
        if let Some(b) = bus {
            b.publish(DomainEvent::JobUpdated { status });
        }
        Ok(())
    }

    /// Return snapshots of all tracked jobs.
    pub fn snapshot(&self) -> Vec<JobStatus> {
        self.jobs.values().map(|j| j.status.clone()).collect()
    }

    /// Compute aggregated counts for Activity and diagnostics panels.
    pub fn diagnostics(&self) -> DiagnosticsSnapshot {
        let mut d = DiagnosticsSnapshot {
            queued: 0,
            running: 0,
            paused: 0,
            completed: 0,
            failed: 0,
            cancelled: 0,
            active_throttle_reason: self.active_throttle_reason.clone(),
        };
        for j in self.jobs.values() {
            match j.status.state {
                JobState::Queued => d.queued += 1,
                JobState::Running => d.running += 1,
                JobState::Paused => d.paused += 1,
                JobState::Completed => d.completed += 1,
                JobState::Failed => d.failed += 1,
                JobState::Cancelled => d.cancelled += 1,
            }
        }
        d
    }

    fn get_mut_or_err(&mut self, job_id: &str) -> NexusResult<&mut ManagedJob> {
        self.jobs.get_mut(job_id).ok_or_else(|| {
            NexusError::new(
                NexusErrorCode::NotFound,
                format!("job '{job_id}' not found"),
                false,
            )
        })
    }
}
