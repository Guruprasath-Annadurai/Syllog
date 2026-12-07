//! Incremental, package-aware Syllog project development service.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use syllog_compiler::{
    CompilationPhase, EditorDiagnostic, EditorPosition, EditorRange, EditorReport,
};
use syllog_project::{Project, Target};
use syllog_workspace::{compile_project_target, target_fingerprint};
use thiserror::Error;
use tokio::sync::{mpsc, oneshot};
use tokio::task::JoinHandle;

/// Monotonic build identifier within one development session.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct BuildId(pub u64);

/// Content-addressed successful build identity.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct ArtifactId {
    /// Target whose output became ready.
    pub target: String,
    /// Lowercase SHA-256 digest of the compiled target, sources, manifest, and lockfile.
    pub digest: String,
}

/// Stable event protocol consumed by terminals and editor integrations.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event", content = "payload", rename_all = "snake_case")]
pub enum DevEvent {
    /// A debounced build began.
    Building(BuildId),
    /// Complete machine-readable compiler outcome.
    Diagnostics(EditorReport),
    /// A successful build is ready.
    Ready(ArtifactId),
    /// Emitted only when an attached managed runtime actually restarts.
    RuntimeRestarted,
}

/// Development-loop timing policy.
#[derive(Clone, Copy, Debug)]
pub struct DevOptions {
    /// Source fingerprint polling interval.
    pub poll_interval: Duration,
    /// Quiet period required before rebuilding a changed target.
    pub debounce: Duration,
}

impl Default for DevOptions {
    fn default() -> Self {
        Self {
            poll_interval: Duration::from_millis(50),
            debounce: Duration::from_millis(100),
        }
    }
}

/// Observable incremental-work counters.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DevStats {
    /// Total target builds executed.
    pub total_builds: u64,
    /// Builds executed per target.
    pub by_target: BTreeMap<String, u64>,
    /// Currently valid ready artifacts by target; cleared on build or dependency failure.
    pub current_artifacts: BTreeMap<String, ArtifactId>,
}

/// Development service startup or runtime failure.
#[derive(Debug, Error)]
pub enum DevError {
    /// A project has no source targets.
    #[error("project has no targets")]
    NoTargets,
    /// The background task failed.
    #[error("development task failed: {0}")]
    Task(#[from] tokio::task::JoinError),
}

/// Controller and structured event stream for a running development service.
pub struct DevHandle {
    events: mpsc::Receiver<DevEvent>,
    shutdown: Option<oneshot::Sender<()>>,
    task: Option<JoinHandle<()>>,
    stats: Arc<Mutex<DevStats>>,
}

impl DevHandle {
    /// Receives the next structured build event.
    pub async fn next_event(&mut self) -> Option<DevEvent> {
        self.events.recv().await
    }

    /// Returns a consistent snapshot of incremental-work counters.
    #[must_use]
    pub fn stats(&self) -> DevStats {
        self.stats
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// Stops polling and waits for the service task to exit.
    ///
    /// # Errors
    ///
    /// Returns an error if the background task panicked or was cancelled.
    pub async fn shutdown(mut self) -> Result<(), DevError> {
        if let Some(sender) = self.shutdown.take() {
            let _ = sender.send(());
        }
        if let Some(task) = self.task.take() {
            task.await?;
        }
        Ok(())
    }
}

/// Starts a debounced, package-aware, target-incremental project development loop.
///
/// # Errors
///
/// Returns an error when the project has no buildable targets.
pub async fn serve(project: Project, options: DevOptions) -> Result<DevHandle, DevError> {
    if project.manifest.targets.is_empty() {
        return Err(DevError::NoTargets);
    }
    let (event_sender, events) = mpsc::channel(64);
    let (shutdown_sender, shutdown) = oneshot::channel();
    let stats = Arc::new(Mutex::new(DevStats::default()));
    let task_stats = Arc::clone(&stats);
    let task = tokio::spawn(async move {
        run_loop(project, options, event_sender, shutdown, task_stats).await;
    });
    tokio::task::yield_now().await;
    Ok(DevHandle {
        events,
        shutdown: Some(shutdown_sender),
        task: Some(task),
        stats,
    })
}

async fn run_loop(
    mut project: Project,
    options: DevOptions,
    sender: mpsc::Sender<DevEvent>,
    mut shutdown: oneshot::Receiver<()>,
    stats: Arc<Mutex<DevStats>>,
) {
    let project_root = project.root.clone();
    let mut interval = tokio::time::interval(options.poll_interval);
    let mut manifest_fp = file_fingerprint(&project_root.join("Syllog.toml"));
    let mut observed = BTreeMap::<String, Option<[u8; 32]>>::new();
    let mut pending = BTreeMap::<String, Instant>::new();
    let mut next_build = 1_u64;

    loop {
        tokio::select! {
            _ = &mut shutdown => break,
            _ = interval.tick() => {
                let current_manifest = file_fingerprint(&project_root.join("Syllog.toml"));
                if current_manifest != manifest_fp {
                    manifest_fp = current_manifest;
                    if let Ok(reloaded) = syllog_project::discover(&project_root) {
                        project = reloaded;
                    }
                }
                observe_changes(&project, &mut observed, &mut pending);
                let ready = pending
                    .iter()
                    .filter(|(_, changed)| changed.elapsed() >= options.debounce)
                    .map(|(name, _)| name.clone())
                    .collect::<Vec<_>>();
                for name in ready {
                    pending.remove(&name);
                    let Some(target) = project
                        .manifest
                        .targets
                        .iter()
                        .find(|target| target.name == name)
                    else {
                        continue;
                    };
                    if !build_target(&project, target, BuildId(next_build), &sender, &stats).await {
                        return;
                    }
                    next_build = next_build.saturating_add(1);
                }
            }
        }
    }
}

const MAX_WATCHED_TARGETS: usize = 256;

fn observe_changes(
    project: &Project,
    observed: &mut BTreeMap<String, Option<[u8; 32]>>,
    pending: &mut BTreeMap<String, Instant>,
) {
    for target in project.manifest.targets.iter().take(MAX_WATCHED_TARGETS) {
        let fingerprint = target_fingerprint(project, target).ok();
        if observed.get(&target.name) != Some(&fingerprint) {
            if observed.len() < MAX_WATCHED_TARGETS || observed.contains_key(&target.name) {
                observed.insert(target.name.clone(), fingerprint);
            }
            if pending.len() < MAX_WATCHED_TARGETS || pending.contains_key(&target.name) {
                pending.insert(target.name.clone(), Instant::now());
            }
        }
    }
}

async fn build_target(
    project: &Project,
    target: &Target,
    build_id: BuildId,
    sender: &mpsc::Sender<DevEvent>,
    stats: &Mutex<DevStats>,
) -> bool {
    {
        let mut current = stats
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        current.total_builds = current.total_builds.saturating_add(1);
        *current.by_target.entry(target.name.clone()).or_default() += 1;
    }
    if sender.send(DevEvent::Building(build_id)).await.is_err() {
        return false;
    }
    match compile_project_target(project, target) {
        Ok(compilation) => {
            let succeeded = compilation.success();
            let report = compilation.editor_report();
            if sender.send(DevEvent::Diagnostics(report)).await.is_err() {
                return false;
            }
            if succeeded {
                let artifact = ArtifactId {
                    target: target.name.clone(),
                    digest: compilation.artifact_digest,
                };
                {
                    let mut current = stats
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner);
                    current
                        .current_artifacts
                        .insert(target.name.clone(), artifact.clone());
                }
                if sender.send(DevEvent::Ready(artifact)).await.is_err() {
                    return false;
                }
            } else {
                let mut current = stats
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                current.current_artifacts.remove(&target.name);
            }
        }
        Err(error) => {
            {
                let mut current = stats
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
                current.current_artifacts.remove(&target.name);
            }
            let report = EditorReport {
                schema_version: 1,
                success: false,
                completed_phases: vec![CompilationPhase::Parse],
                diagnostics: vec![EditorDiagnostic {
                    code: "SYL9003".into(),
                    severity: "error".into(),
                    message: error.to_string(),
                    file: target.path.display().to_string(),
                    phase: CompilationPhase::Parse,
                    range: EditorRange {
                        start: EditorPosition {
                            line: 0,
                            column: 0,
                            byte: 0,
                        },
                        end: EditorPosition {
                            line: 0,
                            column: 0,
                            byte: 0,
                        },
                    },
                }],
            };
            if sender.send(DevEvent::Diagnostics(report)).await.is_err() {
                return false;
            }
        }
    }
    true
}

fn file_fingerprint(path: &PathBuf) -> Option<[u8; 32]> {
    std::fs::read(path)
        .ok()
        .map(|bytes| Sha256::digest(bytes).into())
}
