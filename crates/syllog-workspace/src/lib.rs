//! Canonical package-aware compilation authority for Syllog CLI, dev server, and LSP.

#![allow(clippy::too_many_lines)]
#![allow(dead_code)]
#![allow(clippy::manual_let_else)]
#![allow(missing_docs)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread;
use std::time::Duration;

use anyhow::Context;
use semver::VersionReq;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use syllog_compiler::hir::HirProgram;
use syllog_compiler::{
    CancellationToken, CompilationPhase, CompilerDiagnostic, EditorDiagnostic, EditorPosition,
    EditorRange, EditorReport, PackageSource, analyze_effects, compile_executable,
    compile_executable_cancellable, compile_package_executable_cancellable,
    lower_async_state_machines, lower_to_hir, lower_to_mir, render_human,
};
use syllog_ir::{AsyncStateMachine, CapabilityManifest, MirProgram};
use syllog_package::{ContentAddressedCache, LockedPackage, Resolution, read_lockfile};
use syllog_parser::{Diagnostic, Severity, Span};
use syllog_project::{Project, Target, TargetKind};
use syllog_registry_client::PackageArchive;

/// Complete deterministic outcome of compiling a standalone file or project target.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorkspaceCompilation {
    /// Target name (or filename stem for standalone files).
    pub target_name: String,
    /// Project root or parent directory of standalone source.
    pub root: PathBuf,
    /// Deterministically ordered compiler diagnostics across all files.
    pub diagnostics: Vec<CompilerDiagnostic>,
    /// Project-relative source texts keyed by diagnostic `file` path.
    pub source_texts: BTreeMap<String, String>,
    /// All watched inputs contributing to this target's artifact digest.
    pub watched_files: Vec<PathBuf>,
    /// Lowercase SHA-256 digest over target identity, sources, manifest, and lockfile.
    pub artifact_digest: String,
    /// Lowered MIR program when executable compilation and lowering succeeded.
    pub mir: Option<MirProgram>,
    /// Experimental async state machines extracted from HIR.
    pub async_frames: Vec<AsyncStateMachine>,
    /// Static capability manifest inferred from HIR effects.
    pub capabilities: Option<CapabilityManifest>,
}

impl WorkspaceCompilation {
    /// Returns `true` when compilation and lowering produced no error diagnostics.
    #[must_use]
    pub fn success(&self) -> bool {
        self.mir.is_some()
            && self
                .diagnostics
                .iter()
                .all(|diagnostic| diagnostic.severity != Severity::Error)
    }

    /// Converts all diagnostics into the versioned machine-readable [`EditorReport`].
    #[must_use]
    pub fn editor_report(&self) -> EditorReport {
        EditorReport {
            schema_version: 1,
            success: self.success(),
            completed_phases: vec![
                CompilationPhase::Parse,
                CompilationPhase::TypeCheck,
                CompilationPhase::ExecutableCheck,
                CompilationPhase::MirVerify,
            ],
            diagnostics: self
                .diagnostics
                .iter()
                .map(|diagnostic| EditorDiagnostic {
                    code: diagnostic.code.clone(),
                    severity: match diagnostic.severity {
                        Severity::Error => "error",
                        Severity::Warning => "warning",
                    }
                    .to_owned(),
                    message: diagnostic.message.clone(),
                    file: diagnostic.file.clone(),
                    phase: diagnostic.phase,
                    range: EditorRange {
                        start: EditorPosition {
                            line: diagnostic.span.line.saturating_sub(1),
                            column: diagnostic.span.column.saturating_sub(1),
                            byte: diagnostic.span.start,
                        },
                        end: EditorPosition {
                            line: diagnostic.span.end_line.saturating_sub(1),
                            column: diagnostic.span.end_column.saturating_sub(1),
                            byte: diagnostic.span.end,
                        },
                    },
                })
                .collect(),
        }
    }

    /// Renders human-readable diagnostics using the recorded source texts.
    #[must_use]
    pub fn render_human_diagnostics(&self) -> String {
        let mut rendered = String::new();
        for diagnostic in &self.diagnostics {
            let source = self
                .source_texts
                .get(&diagnostic.file)
                .map_or("", String::as_str);
            rendered.push_str(&render_human(source, std::slice::from_ref(diagnostic)));
        }
        rendered
    }
}

/// Compiles a standalone `.syl` file or discovers and compiles the primary target of a project.
///
/// # Errors
///
/// Returns an error if the path cannot be resolved, project discovery fails, or locked
/// dependencies are missing or invalid.
pub fn compile_path(path: &Path) -> anyhow::Result<WorkspaceCompilation> {
    compile_path_with_overrides(path, &BTreeMap::new())
}

/// Compiles a standalone `.syl` file or project with optional in-memory buffer overrides.
///
/// # Errors
///
/// Returns an error if the path cannot be resolved, project discovery fails, or locked
/// dependencies are missing or invalid.
pub fn compile_path_with_overrides(
    path: &Path,
    overrides: &BTreeMap<PathBuf, String>,
) -> anyhow::Result<WorkspaceCompilation> {
    compile_path_with_overrides_cancellable(path, overrides, || false, |_| {})?
        .context("compilation unexpectedly cancelled")
}

/// Compiles a standalone `.syl` file or project with cooperative cancellation checkpoints.
///
/// Returns `Ok(None)` if `is_cancelled()` returns `true` at a phase boundary (`discovery`,
/// `sources_and_deps`, `frontend_compile`, or `mir_lower`).
///
/// # Errors
///
/// Returns an error if the path cannot be resolved, project discovery fails, or locked
/// dependencies are missing or invalid.
pub fn compile_path_with_overrides_cancellable<F, P>(
    path: &Path,
    overrides: &BTreeMap<PathBuf, String>,
    is_cancelled: F,
    mut on_phase: P,
) -> anyhow::Result<Option<WorkspaceCompilation>>
where
    F: Fn() -> bool + Clone + Send + 'static,
    P: FnMut(&str),
{
    if path.is_file() {
        let canonical = path
            .canonicalize()
            .with_context(|| format!("could not resolve {}", path.display()))?;
        if let Ok(project) = syllog_project::discover(path)
            && let Some(target) = project
                .manifest
                .targets
                .iter()
                .find(|target| target.path == canonical)
        {
            return compile_project_target_with_overrides_cancellable(
                &project,
                target,
                overrides,
                is_cancelled,
                on_phase,
            );
        }
        on_phase("discovery");
        if is_cancelled() {
            return Ok(None);
        }
        match compile_standalone_file_cancellable(&canonical, overrides, is_cancelled, on_phase) {
            Ok(Some(result)) => return Ok(Some(result)),
            Ok(None) => return Ok(None),
            Err(e) => return Err(e),
        }
    }

    let project = syllog_project::discover(path).context("could not discover Syllog project")?;
    let target = select_primary_target(&project)?;
    compile_project_target_with_overrides_cancellable(
        &project,
        target,
        overrides,
        is_cancelled,
        on_phase,
    )
}

/// Compiles a specific [`Target`] inside a [`Project`] using the canonical package pipeline.
///
/// # Errors
///
/// Returns an error if source discovery or locked dependency verification fails.
pub fn compile_project_target(
    project: &Project,
    target: &Target,
) -> anyhow::Result<WorkspaceCompilation> {
    compile_project_target_with_overrides(project, target, &BTreeMap::new())
}

/// Compiles a specific [`Target`] inside a [`Project`] with optional in-memory buffer overrides.
///
/// # Errors
///
/// Returns an error if source discovery or locked dependency verification fails.
pub fn compile_project_target_with_overrides(
    project: &Project,
    target: &Target,
    overrides: &BTreeMap<PathBuf, String>,
) -> anyhow::Result<WorkspaceCompilation> {
    compile_project_target_with_overrides_cancellable(project, target, overrides, || false, |_| {})?
        .context("compilation unexpectedly cancelled")
}

fn compile_project_target_with_overrides_cancellable<F, P>(
    project: &Project,
    target: &Target,
    overrides: &BTreeMap<PathBuf, String>,
    is_cancelled: F,
    mut on_phase: P,
) -> anyhow::Result<Option<WorkspaceCompilation>>
where
    F: Fn() -> bool + Clone + Send + 'static,
    P: FnMut(&str),
{
    #[allow(clippy::too_many_lines)]
    on_phase("discovery");
    let paths = collect_target_syl_sources_with_overrides(project, target, overrides)?;
    if is_cancelled() {
        return Ok(None);
    }
    let has_dependencies = !project.manifest.dependencies.is_empty();
    let watched_files = target_watched_files(project, target)?;

    if paths.len() == 1 && !has_dependencies {
        on_phase("sources_and_deps");
        let file_path = &paths[0];
        let source = read_source_with_override(file_path, overrides)?;
        if is_cancelled() {
            return Ok(None);
        }
        let display_name = relative_display(&project.root, file_path);
        on_phase("frontend_compile");
        let cancel_token = CancellationToken::new();
        let is_cancelled_clone = is_cancelled.clone();
        let stop_polling = Arc::new(AtomicBool::new(false));
        let stop_polling_clone = stop_polling.clone();
        let cancel_token_for_poll = cancel_token.clone();
        let polling_handle = thread::spawn(move || {
            while !stop_polling_clone.load(Ordering::Acquire) {
                if is_cancelled_clone() {
                    cancel_token_for_poll.cancel();
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
        });

        let mut result = compile_single_source_cancellable(
            &target.name,
            &project.root,
            &display_name,
            &source,
            watched_files,
            &cancel_token,
        );

        stop_polling.store(true, Ordering::Release);
        polling_handle.join().ok();

        if is_cancelled() {
            return Ok(None);
        }
        result.artifact_digest = compute_target_digest(project, target, &result.source_texts, &[]);
        return Ok(Some(result));
    }

    on_phase("sources_and_deps");
    let mut source_texts = BTreeMap::new();
    let mut sources = Vec::with_capacity(paths.len());
    for file_path in &paths {
        if is_cancelled() {
            return Ok(None);
        }
        let source = read_source_with_override(file_path, overrides)?;
        let file = relative_display(&project.root, file_path);
        source_texts.insert(file.clone(), source.clone());
        sources.push(PackageSource { file, source });
    }

    let dependencies = load_locked_dependency_sources(project)?;
    if is_cancelled() {
        return Ok(None);
    }
    for dependency in &dependencies {
        source_texts.insert(dependency.file.clone(), dependency.source.clone());
    }
    let dependency_files: Vec<String> = dependencies.iter().map(|d| d.file.clone()).collect();
    sources.extend(dependencies);

    let artifact_digest = compute_target_digest(project, target, &source_texts, &dependency_files);
    on_phase("frontend_compile");
    let cancel_token = CancellationToken::new();
    let is_cancelled_clone = is_cancelled.clone();
    let is_cancelled_for_poll = is_cancelled.clone();

    // Bridge: spawn a polling task that watches the external cancellation
    // callback and cancels the compiler token when triggered.
    let stop_polling = Arc::new(AtomicBool::new(false));
    let stop_polling_clone = stop_polling.clone();
    let cancel_token_for_poll = cancel_token.clone();
    let polling_handle = thread::spawn(move || {
        while !stop_polling_clone.load(Ordering::Acquire) {
            if is_cancelled_for_poll() {
                cancel_token_for_poll.cancel();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
    });

    let compilation = {
        let token = cancel_token.clone();
        compile_package_executable_cancellable(sources, &token)
    };

    stop_polling.store(true, Ordering::Release);
    polling_handle.join().ok();

    if is_cancelled_clone() {
        return Ok(None);
    }
    let Some(compilation) = compilation else {
        return Ok(None);
    };
    if !compilation.success() {
        return Ok(Some(WorkspaceCompilation {
            target_name: target.name.clone(),
            root: project.root.clone(),
            diagnostics: compilation.diagnostics,
            source_texts,
            watched_files,
            artifact_digest,
            mir: None,
            async_frames: Vec::new(),
            capabilities: None,
        }));
    }

    let Some(hir) = compilation.hir else {
        anyhow::bail!("successful package compilation produces linked HIR");
    };
    on_phase("mir_lower");
    if is_cancelled() {
        return Ok(None);
    }
    Ok(Some(lower_hir_bundle(
        target.name.clone(),
        project.root.clone(),
        &hir,
        compilation.diagnostics,
        source_texts,
        watched_files,
        artifact_digest,
    )))
}

/// Selects the primary executable target (`bin` preferred, else first target).
///
/// # Errors
///
/// Returns an error if the manifest defines no targets.
pub fn select_primary_target(project: &Project) -> anyhow::Result<&Target> {
    project
        .manifest
        .targets
        .iter()
        .find(|target| target.kind == TargetKind::Bin)
        .or_else(|| project.manifest.targets.first())
        .context("project has no build targets")
}

/// Returns all files whose modification affects `target` (`Syllog.toml`, `Syllog.lock`, and `.syl` sources).
///
/// # Errors
///
/// Returns an error if the source directory cannot be read.
pub fn target_watched_files(project: &Project, target: &Target) -> anyhow::Result<Vec<PathBuf>> {
    let mut files = collect_target_syl_sources(project, target)?;
    let manifest_path = project.root.join("Syllog.toml");
    if manifest_path.is_file() {
        files.push(manifest_path);
    }
    let lockfile_path = project.root.join("Syllog.lock");
    if lockfile_path.is_file() {
        files.push(lockfile_path);
    }
    files.extend(locked_dependency_archive_paths(project));
    files.sort();
    files.dedup();
    Ok(files)
}

fn locked_dependency_archive_paths(project: &Project) -> Vec<PathBuf> {
    if project.manifest.dependencies.is_empty() {
        return Vec::new();
    }
    let Ok(resolution) = read_lockfile(&project.root.join("Syllog.lock")) else {
        return Vec::new();
    };
    let vendor = project.root.join("vendor");
    let cache = ContentAddressedCache::new(project.root.join(".syllog/cache"));
    let mut paths = Vec::with_capacity(resolution.packages.len());
    for package in &resolution.packages {
        if vendor.is_dir() {
            paths.push(vendor_package_root(&vendor, package).join(".syllog-package"));
        } else if let Ok(cache_path) = cache.path_for(&package.checksum) {
            paths.push(cache_path);
        }
    }
    paths
}

const MAX_SOURCE_FILES: usize = 1024;
const MAX_DIRECTORY_DEPTH: usize = 64;
const MAX_SOURCE_BYTES: u64 = 1_048_576;

fn collect_target_syl_sources(project: &Project, target: &Target) -> anyhow::Result<Vec<PathBuf>> {
    collect_target_syl_sources_with_overrides(project, target, &BTreeMap::new())
}

#[allow(clippy::too_many_lines)]
fn collect_target_syl_sources_with_overrides(
    project: &Project,
    target: &Target,
    overrides: &BTreeMap<PathBuf, String>,
) -> anyhow::Result<Vec<PathBuf>> {
    let root_canon = project
        .root
        .canonicalize()
        .with_context(|| format!("could not resolve project root {}", project.root.display()))?;
    let target_canon = target
        .path
        .canonicalize()
        .with_context(|| format!("could not resolve target {}", target.path.display()))?;
    if !target_canon.starts_with(&root_canon) {
        anyhow::bail!(
            "target path {} escapes project root {}",
            target.path.display(),
            project.root.display()
        );
    }

    let source_root = target.path.parent().unwrap_or(&project.root);
    let mut candidates = collect_syl_sources(source_root)?;
    let other_targets: BTreeSet<PathBuf> = project
        .manifest
        .targets
        .iter()
        .filter_map(|other| {
            let canon = other
                .path
                .canonicalize()
                .unwrap_or_else(|_| other.path.clone());
            (canon != target_canon).then_some(canon)
        })
        .collect();
    candidates.retain(|path| {
        let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
        canon.starts_with(&root_canon) && !other_targets.contains(&canon)
    });
    if !candidates
        .iter()
        .any(|p| p.canonicalize().unwrap_or_else(|_| p.clone()) == target_canon)
    {
        candidates.push(target_canon.clone());
    }

    let mut module_map: BTreeMap<Vec<String>, Vec<PathBuf>> = BTreeMap::new();
    let mut own_module_map: BTreeMap<PathBuf, Vec<String>> = BTreeMap::new();
    let mut imports_map: BTreeMap<PathBuf, Vec<Vec<String>>> = BTreeMap::new();
    let mut path_map: BTreeMap<PathBuf, PathBuf> = BTreeMap::new();

    for path in &candidates {
        let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
        path_map.insert(canon.clone(), path.clone());
        let Ok(source) = read_source_with_override(path, overrides) else {
            continue;
        };
        if let Ok(ast) = syllog_parser::parse_syl(&source) {
            if let Some(module) = &ast.module {
                module_map
                    .entry(module.path.clone())
                    .or_default()
                    .push(canon.clone());
                own_module_map.insert(canon.clone(), module.path.clone());
            }
            let mut imports = Vec::new();
            for imp in &ast.imports {
                if imp.path.len() >= 2 {
                    imports.push(imp.path[..imp.path.len() - 1].to_vec());
                }
            }
            imports_map.insert(canon, imports);
        } else {
            let mut imports = Vec::new();
            for line in source.lines() {
                let trimmed = line.trim();
                if let Some(rest) = trimmed
                    .strip_prefix("module ")
                    .and_then(|s| s.strip_suffix(';'))
                {
                    let segs: Vec<String> = rest.split("::").map(|s| s.trim().to_owned()).collect();
                    if !segs.is_empty() {
                        module_map
                            .entry(segs.clone())
                            .or_default()
                            .push(canon.clone());
                        own_module_map.insert(canon.clone(), segs);
                    }
                } else if let Some(rest) = trimmed
                    .strip_prefix("use ")
                    .and_then(|s| s.strip_suffix(';'))
                {
                    let path_part = rest.split(" as ").next().unwrap_or(rest).trim();
                    let segs: Vec<String> =
                        path_part.split("::").map(|s| s.trim().to_owned()).collect();
                    if segs.len() >= 2 {
                        imports.push(segs[..segs.len() - 1].to_vec());
                    }
                }
            }
            imports_map.insert(canon, imports);
        }
    }

    let mut visited = BTreeSet::new();
    let mut queue = vec![target_canon.clone()];
    while let Some(current) = queue.pop() {
        if !visited.insert(current.clone()) {
            continue;
        }
        if let Some(own_mod) = own_module_map.get(&current)
            && let Some(siblings) = module_map.get(own_mod)
        {
            for sibling in siblings {
                if !visited.contains(sibling) {
                    queue.push(sibling.clone());
                }
            }
        }
        if let Some(imports) = imports_map.get(&current) {
            for mod_path in imports {
                if let Some(dep_paths) = module_map.get(mod_path) {
                    for dep in dep_paths {
                        if !visited.contains(dep) {
                            queue.push(dep.clone());
                        }
                    }
                }
            }
        }
    }

    let mut result: Vec<PathBuf> = visited
        .into_iter()
        .map(|canon| path_map.get(&canon).cloned().unwrap_or(canon))
        .collect();
    result.sort();
    Ok(result)
}

/// Computes a deterministic SHA-256 fingerprint for `target` across all watched files.
///
/// # Errors
///
/// Returns an error if watched files cannot be enumerated.
pub fn target_fingerprint(project: &Project, target: &Target) -> anyhow::Result<[u8; 32]> {
    let files = target_watched_files(project, target)?;
    let mut hasher = Sha256::new();
    hasher.update(target.name.as_bytes());
    hasher.update([0]);
    for file in files {
        let rel = relative_display(&project.root, &file);
        hasher.update(rel.as_bytes());
        hasher.update([0]);
        if let Ok(bytes) = fs::read(&file) {
            hasher.update([1]);
            hasher.update((bytes.len() as u64).to_le_bytes());
            hasher.update(bytes);
        } else {
            hasher.update([0]);
        }
        hasher.update([0xff]);
    }
    Ok(hasher.finalize().into())
}

/// Discovers `.syl` source paths for a standalone file or project target.
///
/// # Errors
///
/// Returns an error if the path cannot be resolved or no `.syl` sources exist.
pub fn project_source_paths(path: &Path) -> anyhow::Result<Vec<PathBuf>> {
    if path.is_file() {
        let canonical = path
            .canonicalize()
            .with_context(|| format!("could not resolve {}", path.display()))?;
        let Ok(project) = syllog_project::discover(path) else {
            return Ok(vec![canonical]);
        };
        if let Some(target) = project
            .manifest
            .targets
            .iter()
            .find(|target| target.path == canonical)
        {
            return collect_target_syl_sources(&project, target);
        }
        return Ok(vec![canonical]);
    }
    let project = syllog_project::discover(path).context("could not discover Syllog project")?;
    let target = select_primary_target(&project)?;
    collect_target_syl_sources(&project, target)
}

/// Collects all non-symlink `.syl` files below `root` in deterministic sorted order.
///
/// # Errors
///
/// Returns an error if `root` cannot be read, contains no `.syl` files, or exceeds bounds.
pub fn collect_syl_sources(root: &Path) -> anyhow::Result<Vec<PathBuf>> {
    let mut pending = vec![(root.to_owned(), 0_usize)];
    let mut sources = Vec::new();
    while let Some((directory, depth)) = pending.pop() {
        if depth > MAX_DIRECTORY_DEPTH {
            anyhow::bail!(
                "source directory depth exceeds limit ({MAX_DIRECTORY_DEPTH}) at {}",
                directory.display()
            );
        }
        for entry in fs::read_dir(&directory)
            .with_context(|| format!("could not read source directory {}", directory.display()))?
        {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_symlink() {
                continue;
            }
            if file_type.is_dir() {
                pending.push((entry.path(), depth + 1));
            } else if file_type.is_file()
                && entry
                    .path()
                    .extension()
                    .is_some_and(|extension| extension == "syl")
            {
                let metadata = entry.metadata()?;
                if metadata.len() > MAX_SOURCE_BYTES {
                    anyhow::bail!(
                        "source file {} exceeds maximum size ({MAX_SOURCE_BYTES} bytes)",
                        entry.path().display()
                    );
                }
                sources.push(entry.path());
                if sources.len() > MAX_SOURCE_FILES {
                    anyhow::bail!("source file count exceeds limit ({MAX_SOURCE_FILES})");
                }
            }
        }
    }
    sources.sort();
    if sources.is_empty() {
        anyhow::bail!("no .syl sources found below {}", root.display());
    }
    Ok(sources)
}

/// Loads and verifies all locked dependency `.syl` sources from `vendor/` or `.syllog/cache`.
///
/// # Errors
///
/// Returns an error if `Syllog.lock` is missing/invalid, a dependency is missing, or any archive
/// fails checksum or metadata verification.
pub fn load_locked_dependency_sources(project: &Project) -> anyhow::Result<Vec<PackageSource>> {
    if project.manifest.dependencies.is_empty() {
        return Ok(Vec::new());
    }
    let resolution = read_lockfile(&project.root.join("Syllog.lock"))
        .context("dependencies require a valid Syllog.lock")?;
    if resolution.format != 1 {
        anyhow::bail!("unsupported Syllog.lock format {}", resolution.format);
    }
    validate_lock_graph(project, &resolution)?;
    let vendor = project.root.join("vendor");
    let cache = ContentAddressedCache::new(project.root.join(".syllog/cache"));
    let mut sources = Vec::new();
    for package in &resolution.packages {
        let bytes = if vendor.is_dir() {
            let path = vendor_package_root(&vendor, package).join(".syllog-package");
            fs::read(&path).with_context(|| {
                format!(
                    "vendored package {} {} is incomplete: missing {}",
                    package.name,
                    package.version,
                    path.display()
                )
            })?
        } else {
            cache.load(&package.checksum).with_context(|| {
                format!(
                    "locked package {} {} is unavailable in the offline cache",
                    package.name, package.version
                )
            })?
        };
        let archive = PackageArchive::from_bytes(&bytes)
            .with_context(|| format!("invalid archive for package {}", package.name))?;
        verify_locked_archive(package, &archive)?;
        for file in archive.files {
            if Path::new(&file.path)
                .extension()
                .is_some_and(|extension| extension == "syl")
            {
                let source = String::from_utf8(file.content).with_context(|| {
                    format!("package {} source {} is not UTF-8", package.name, file.path)
                })?;
                sources.push(PackageSource {
                    file: format!(
                        "dependencies/{}-{}/{}",
                        package.name, package.version, file.path
                    ),
                    source,
                });
            }
        }
    }
    Ok(sources)
}

/// Verifies a package archive's name, version, SHA-256 checksum, and dependency metadata.
///
/// # Errors
///
/// Returns an error on any identity, checksum, or dependency mismatch.
pub fn verify_locked_archive(
    package: &LockedPackage,
    archive: &PackageArchive,
) -> anyhow::Result<()> {
    if archive.name != package.name || archive.version != package.version {
        anyhow::bail!(
            "archive identity {} {} does not match lockfile package {} {}",
            archive.name,
            archive.version,
            package.name,
            package.version
        );
    }
    let actual = archive.checksum()?;
    if actual != package.checksum {
        anyhow::bail!(
            "archive checksum mismatch for {} {}: expected {}, computed {}",
            package.name,
            package.version,
            package.checksum,
            actual
        );
    }
    let archive_dependencies = archive.dependencies.keys().collect::<Vec<_>>();
    let locked_dependencies = package.dependencies.keys().collect::<Vec<_>>();
    if archive_dependencies != locked_dependencies {
        anyhow::bail!(
            "archive dependency metadata for {} {} does not match Syllog.lock",
            package.name,
            package.version
        );
    }
    for (name, requirement) in &archive.dependencies {
        let requirement = VersionReq::parse(requirement).with_context(|| {
            format!(
                "archive {} {} has invalid requirement for {name}",
                package.name, package.version
            )
        })?;
        if !requirement.matches(&package.dependencies[name]) {
            anyhow::bail!(
                "locked dependency {name} {} does not satisfy archive requirement {requirement}",
                package.dependencies[name]
            );
        }
    }
    Ok(())
}

/// Validates that `Syllog.lock` satisfies all manifest dependencies with no duplicates or orphans.
///
/// # Errors
///
/// Returns an error if duplicate, missing, mismatched, or unreachable packages exist.
pub fn validate_lock_graph(project: &Project, resolution: &Resolution) -> anyhow::Result<()> {
    let mut packages = BTreeMap::new();
    for package in &resolution.packages {
        if packages.insert(&package.name, package).is_some() {
            anyhow::bail!("Syllog.lock contains duplicate package '{}'", package.name);
        }
    }
    for (name, dependency) in &project.manifest.dependencies {
        let package = packages
            .get(name)
            .with_context(|| format!("Syllog.lock does not contain direct dependency '{name}'"))?;
        let requirement = VersionReq::parse(&dependency.requirement).with_context(|| {
            format!("manifest has invalid version requirement for dependency '{name}'")
        })?;
        if !requirement.matches(&package.version) {
            anyhow::bail!(
                "locked package {name} {} does not satisfy manifest requirement {requirement}",
                package.version
            );
        }
    }
    for package in &resolution.packages {
        for (dependency, expected_version) in &package.dependencies {
            let resolved = packages.get(dependency).with_context(|| {
                format!(
                    "Syllog.lock omits dependency '{dependency}' required by {} {}",
                    package.name, package.version
                )
            })?;
            if resolved.version != *expected_version {
                anyhow::bail!(
                    "Syllog.lock selects {} for {dependency}, but {} {} requires {expected_version}",
                    resolved.version,
                    package.name,
                    package.version
                );
            }
        }
    }
    let mut reachable = BTreeSet::new();
    let mut pending = project
        .manifest
        .dependencies
        .keys()
        .cloned()
        .collect::<Vec<_>>();
    while let Some(name) = pending.pop() {
        if !reachable.insert(name.clone()) {
            continue;
        }
        if let Some(package) = packages.get(&name) {
            pending.extend(package.dependencies.keys().cloned());
        }
    }
    if let Some(package) = resolution
        .packages
        .iter()
        .find(|package| !reachable.contains(&package.name))
    {
        anyhow::bail!(
            "Syllog.lock contains unreachable package '{}'; regenerate the lockfile",
            package.name
        );
    }
    Ok(())
}

fn compile_standalone_file(
    canonical: &Path,
    overrides: &BTreeMap<PathBuf, String>,
) -> anyhow::Result<WorkspaceCompilation> {
    let source = read_source_with_override(canonical, overrides)?;
    let root = canonical
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let target_name = canonical
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("main")
        .to_owned();
    let display = canonical.display().to_string();
    Ok(compile_single_source(
        &target_name,
        &root,
        &display,
        &source,
        vec![canonical.to_path_buf()],
    ))
}

fn compile_standalone_file_cancellable(
    canonical: &Path,
    overrides: &BTreeMap<PathBuf, String>,
    is_cancelled: impl Fn() -> bool + Clone + Send + 'static,
    mut on_phase: impl FnMut(&str),
) -> anyhow::Result<Option<WorkspaceCompilation>> {
    on_phase("discovery");
    if is_cancelled() {
        return Ok(None);
    }
    let source = read_source_with_override(canonical, overrides)?;
    let root = canonical
        .parent()
        .map_or_else(|| PathBuf::from("."), Path::to_path_buf);
    let target_name = canonical
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("main")
        .to_owned();
    let display = canonical.display().to_string();

    on_phase("frontend_compile");
    if is_cancelled() {
        return Ok(None);
    }
    let cancel_token = CancellationToken::new();
    let is_cancelled_clone = is_cancelled.clone();
    let stop_polling = Arc::new(AtomicBool::new(false));
    let stop_polling_clone = stop_polling.clone();
    let cancel_token_for_poll = cancel_token.clone();
    let polling_handle = thread::spawn(move || {
        while !stop_polling_clone.load(Ordering::Acquire) {
            if is_cancelled_clone() {
                cancel_token_for_poll.cancel();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
    });

    let result = compile_single_source_cancellable(
        &target_name,
        &root,
        &display,
        &source,
        vec![canonical.to_path_buf()],
        &cancel_token,
    );

    stop_polling.store(true, Ordering::Release);
    polling_handle.join().ok();

    if is_cancelled() {
        return Ok(None);
    }
    Ok(Some(result))
}

fn compile_single_source(
    target_name: &str,
    root: &Path,
    display_name: &str,
    source: &str,
    watched_files: Vec<PathBuf>,
) -> WorkspaceCompilation {
    let mut source_texts = BTreeMap::new();
    source_texts.insert(display_name.to_owned(), source.to_owned());
    let artifact_digest = format!("{:x}", Sha256::digest(source.as_bytes()));
    let compilation = compile_executable(display_name, source);
    if !compilation.success() {
        return WorkspaceCompilation {
            target_name: target_name.to_owned(),
            root: root.to_path_buf(),
            diagnostics: compilation.diagnostics,
            source_texts,
            watched_files,
            artifact_digest,
            mir: None,
            async_frames: Vec::new(),
            capabilities: None,
        };
    }
    let ast = compilation
        .ast
        .as_ref()
        .expect("successful compilation has AST");
    let symbols = compilation
        .symbols
        .as_ref()
        .expect("successful compilation has symbols");
    let hir = match lower_to_hir(ast, symbols) {
        Ok(hir) => hir,
        Err(hir_diagnostics) => {
            return WorkspaceCompilation {
                target_name: target_name.to_owned(),
                root: root.to_path_buf(),
                diagnostics: hir_diagnostics
                    .into_iter()
                    .map(|diagnostic| CompilerDiagnostic {
                        phase: CompilationPhase::HirLower,
                        diagnostic,
                    })
                    .collect(),
                source_texts,
                watched_files,
                artifact_digest,
                mir: None,
                async_frames: Vec::new(),
                capabilities: None,
            };
        }
    };
    lower_hir_bundle(
        target_name.to_owned(),
        root.to_path_buf(),
        &hir,
        compilation.diagnostics,
        source_texts,
        watched_files,
        artifact_digest,
    )
}

fn compile_single_source_cancellable(
    target_name: &str,
    root: &Path,
    display_name: &str,
    source: &str,
    watched_files: Vec<PathBuf>,
    token: &CancellationToken,
) -> WorkspaceCompilation {
    let mut source_texts = BTreeMap::new();
    source_texts.insert(display_name.to_owned(), source.to_owned());
    let artifact_digest = format!("{:x}", Sha256::digest(source.as_bytes()));
    let Some(compilation) = compile_executable_cancellable(display_name, source, token) else {
        return WorkspaceCompilation {
            target_name: target_name.to_owned(),
            root: root.to_path_buf(),
            diagnostics: Vec::new(),
            source_texts,
            watched_files,
            artifact_digest,
            mir: None,
            async_frames: Vec::new(),
            capabilities: None,
        };
    };
    if !compilation.success() {
        return WorkspaceCompilation {
            target_name: target_name.to_owned(),
            root: root.to_path_buf(),
            diagnostics: compilation.diagnostics,
            source_texts,
            watched_files,
            artifact_digest,
            mir: None,
            async_frames: Vec::new(),
            capabilities: None,
        };
    }
    let ast = compilation
        .ast
        .as_ref()
        .expect("successful compilation has AST");
    let symbols = compilation
        .symbols
        .as_ref()
        .expect("successful compilation has symbols");
    let hir = match lower_to_hir(ast, symbols) {
        Ok(hir) => hir,
        Err(hir_diagnostics) => {
            return WorkspaceCompilation {
                target_name: target_name.to_owned(),
                root: root.to_path_buf(),
                diagnostics: hir_diagnostics
                    .into_iter()
                    .map(|diagnostic| CompilerDiagnostic {
                        phase: CompilationPhase::HirLower,
                        diagnostic,
                    })
                    .collect(),
                source_texts,
                watched_files,
                artifact_digest,
                mir: None,
                async_frames: Vec::new(),
                capabilities: None,
            };
        }
    };
    lower_hir_bundle(
        target_name.to_owned(),
        root.to_path_buf(),
        &hir,
        compilation.diagnostics,
        source_texts,
        watched_files,
        artifact_digest,
    )
}

fn lower_hir_bundle(
    target_name: String,
    root: PathBuf,
    hir: &HirProgram,
    mut diagnostics: Vec<CompilerDiagnostic>,
    source_texts: BTreeMap<String, String>,
    watched_files: Vec<PathBuf>,
    artifact_digest: String,
) -> WorkspaceCompilation {
    let capabilities = match analyze_effects(hir) {
        Ok(report) => Some(report.manifest),
        Err(errors) => {
            for error in errors {
                diagnostics.push(CompilerDiagnostic {
                    phase: CompilationPhase::EffectCheck,
                    diagnostic: Diagnostic {
                        code: error.code.into(),
                        severity: Severity::Error,
                        message: error.message,
                        file: "<package>".into(),
                        span: error.span,
                    },
                });
            }
            return WorkspaceCompilation {
                target_name,
                root,
                diagnostics,
                source_texts,
                watched_files,
                artifact_digest,
                mir: None,
                async_frames: Vec::new(),
                capabilities: None,
            };
        }
    };

    let async_frames = match lower_async_state_machines(hir) {
        Ok(frames) => frames,
        Err(error) => {
            diagnostics.push(CompilerDiagnostic {
                phase: CompilationPhase::MirLower,
                diagnostic: Diagnostic {
                    code: "SYL3201".into(),
                    severity: Severity::Error,
                    message: error.to_string(),
                    file: "<package>".into(),
                    span: Span::default(),
                },
            });
            return WorkspaceCompilation {
                target_name,
                root,
                diagnostics,
                source_texts,
                watched_files,
                artifact_digest,
                mir: None,
                async_frames: Vec::new(),
                capabilities,
            };
        }
    };

    let mir = match lower_to_mir(hir) {
        Ok(mir) => Some(mir),
        Err(mir_diagnostics) => {
            diagnostics.extend(mir_diagnostics.into_iter().map(|diagnostic| {
                let phase = if diagnostic.code == "SYL3102" {
                    CompilationPhase::MirVerify
                } else {
                    CompilationPhase::MirLower
                };
                CompilerDiagnostic { phase, diagnostic }
            }));
            None
        }
    };

    WorkspaceCompilation {
        target_name,
        root,
        diagnostics,
        source_texts,
        watched_files,
        artifact_digest,
        mir,
        async_frames,
        capabilities,
    }
}

fn compute_target_digest(
    project: &Project,
    target: &Target,
    source_texts: &BTreeMap<String, String>,
    dependency_files: &[String],
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(target.name.as_bytes());
    hasher.update([0]);
    if let Ok(manifest) = fs::read(project.root.join("Syllog.toml")) {
        hasher.update(manifest);
    }
    hasher.update([0]);
    if let Ok(lockfile) = fs::read(project.root.join("Syllog.lock")) {
        hasher.update(lockfile);
    }
    hasher.update([0]);
    for (file, text) in source_texts {
        hasher.update(file.as_bytes());
        hasher.update([0]);
        hasher.update(text.as_bytes());
        hasher.update([0xff]);
    }
    for dep in dependency_files {
        hasher.update(dep.as_bytes());
        hasher.update([0]);
    }
    for archive_path in locked_dependency_archive_paths(project) {
        let rel = relative_display(&project.root, &archive_path);
        hasher.update(rel.as_bytes());
        hasher.update([0]);
        if let Ok(bytes) = fs::read(&archive_path) {
            hasher.update([1]);
            hasher.update(Sha256::digest(bytes));
        } else {
            hasher.update([0]);
        }
    }
    format!("{:x}", hasher.finalize())
}

fn read_source_with_override(
    path: &Path,
    overrides: &BTreeMap<PathBuf, String>,
) -> anyhow::Result<String> {
    if let Some(content) = overrides.get(path) {
        return Ok(content.clone());
    }
    if let Ok(canonical) = path.canonicalize() {
        if let Some(content) = overrides.get(&canonical) {
            return Ok(content.clone());
        }
        for (key, content) in overrides {
            if key.canonicalize().ok().as_ref() == Some(&canonical) {
                return Ok(content.clone());
            }
        }
    }
    fs::read_to_string(path).with_context(|| format!("could not read {}", path.display()))
}

fn relative_display(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn vendor_package_root(vendor: &Path, package: &LockedPackage) -> PathBuf {
    vendor.join(format!("{}-{}", package.name, package.version))
}
