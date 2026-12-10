//! Syllog compilation orchestration and diagnostic presentation.

mod async_lower;
pub mod database;
mod effects;
mod executable;
pub mod hir;
mod lower;
mod mir_lower;
mod package;

pub use async_lower::{AsyncLowerError, lower_async_state_machines};
pub use effects::{EffectAnalysis, EffectError, analyze_effects};
pub use executable::validate_executable_subset;
pub use lower::lower_to_hir;
pub use mir_lower::lower_to_mir;
pub use package::{
    PackageCompilation, PackageSource, compile_package, compile_package_executable,
    compile_package_executable_cancellable,
};

use serde::{Deserialize, Serialize};
use std::fmt::Write as _;
use std::ops::Deref;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use syllog_parser::{Ast, Diagnostic, Severity};
use syllog_semantic::SymbolTable;

/// Cancellation token for cooperative compiler cancellation.
///
/// Multiple compilation requests can share a token, or each can have its own.
/// Cancellation is checked at phase boundaries and within long-running operations.
#[derive(Debug, Clone, Default)]
pub struct CancellationToken {
    cancelled: Arc<AtomicBool>,
}

impl CancellationToken {
    /// Creates a new uncancelled token.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Signals cancellation to any worker observing this token.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// Returns `true` if cancellation has been requested.
    #[must_use]
    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
}

/// A cancellation predicate for cooperative cancellation.
/// Accepts any callable that returns `true` when cancellation is requested.
pub type CancellationPredicate = dyn Fn() -> bool + Send + Sync;

/// Checks the cancellation predicate and returns `None` if cancelled.
#[inline]
pub fn check_cancelled(cancelled: &CancellationPredicate) -> Option<()> {
    if cancelled() { None } else { Some(()) }
}

/// A front-end compilation phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompilationPhase {
    /// Source parsing.
    Parse,
    /// Domain configuration validation.
    Validate,
    /// Symbol and type-name resolution.
    Resolve,
    /// Expression and contract type checking.
    TypeCheck,
    /// Affine ownership, borrowing, and region checking.
    Ownership,
    /// Whole-program effect inference and bound validation.
    EffectCheck,
    /// Typed AST to HIR lowering.
    HirLower,
    /// Async HIR to resumable frame lowering and verification.
    AsyncLower,
    /// Typed HIR to control-flow MIR lowering.
    MirLower,
    /// Structural, typing, and ownership verification of produced MIR.
    MirVerify,
    /// Closed-profile validation shared by the reference execution paths.
    ExecutableCheck,
}

impl std::fmt::Display for CompilationPhase {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::Parse => "parse",
            Self::Validate => "validate",
            Self::Resolve => "resolve",
            Self::TypeCheck => "type_check",
            Self::Ownership => "ownership",
            Self::EffectCheck => "effect_check",
            Self::HirLower => "hir_lower",
            Self::AsyncLower => "async_lower",
            Self::MirLower => "mir_lower",
            Self::MirVerify => "mir_verify",
            Self::ExecutableCheck => "executable_check",
        })
    }
}

/// A diagnostic attributed to the phase that emitted it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompilerDiagnostic {
    /// Emitting phase.
    pub phase: CompilationPhase,
    /// Source diagnostic.
    #[serde(flatten)]
    pub diagnostic: Diagnostic,
}

impl Deref for CompilerDiagnostic {
    type Target = Diagnostic;

    fn deref(&self) -> &Self::Target {
        &self.diagnostic
    }
}

/// Complete result of a front-end compilation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Compilation {
    /// Logical source filename.
    pub file: String,
    /// Parsed syntax tree when parsing succeeded.
    pub ast: Option<Ast>,
    /// Resolved symbols when semantic analysis ran.
    pub symbols: Option<SymbolTable>,
    /// Attempted phases in order. A failing parse terminates the sequence.
    pub completed_phases: Vec<CompilationPhase>,
    /// All phased diagnostics.
    pub diagnostics: Vec<CompilerDiagnostic>,
}

impl Compilation {
    /// Reports whether the compilation emitted no error diagnostics.
    #[must_use]
    pub fn success(&self) -> bool {
        !self
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.severity == Severity::Error)
    }
}

/// Runs parsing, configuration validation, resolution, and type checking.
#[must_use]
pub fn compile(file: impl Into<String>, source: &str) -> Compilation {
    let file = file.into();
    let parsed = syllog_parser::check_syl(file.clone(), source);
    let mut diagnostics: Vec<_> = parsed
        .diagnostics
        .into_iter()
        .map(|diagnostic| CompilerDiagnostic {
            phase: parser_phase(&diagnostic.code),
            diagnostic,
        })
        .collect();

    let Some(ast) = parsed.ast else {
        return Compilation {
            file,
            ast: None,
            symbols: None,
            completed_phases: vec![CompilationPhase::Parse],
            diagnostics,
        };
    };

    let analysis = syllog_semantic::analyze(&file, &ast);
    diagnostics.extend(
        analysis
            .diagnostics
            .into_iter()
            .map(|diagnostic| CompilerDiagnostic {
                phase: semantic_phase(&diagnostic.code),
                diagnostic,
            }),
    );
    let effect_eligible = diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error);
    let mut ran_effects = false;
    if effect_eligible {
        match lower_to_hir(&ast, &analysis.symbols) {
            Ok(hir) => {
                ran_effects = true;
                if let Err(effect_errors) = analyze_effects(&hir) {
                    diagnostics.extend(effect_errors.into_iter().map(|error| CompilerDiagnostic {
                        phase: CompilationPhase::EffectCheck,
                        diagnostic: Diagnostic {
                            code: error.code.into(),
                            severity: Severity::Error,
                            message: error.message,
                            file: file.clone(),
                            span: error.span,
                        },
                    }));
                }
            }
            Err(hir_errors) => diagnostics.extend(hir_errors.into_iter().map(|mut diagnostic| {
                diagnostic.file.clone_from(&file);
                CompilerDiagnostic {
                    phase: CompilationPhase::TypeCheck,
                    diagnostic,
                }
            })),
        }
    }
    let mut completed_phases = vec![
        CompilationPhase::Parse,
        CompilationPhase::Validate,
        CompilationPhase::Resolve,
        CompilationPhase::TypeCheck,
        CompilationPhase::Ownership,
    ];
    if ran_effects {
        completed_phases.push(CompilationPhase::EffectCheck);
    }
    Compilation {
        file,
        ast: Some(ast),
        symbols: Some(analysis.symbols),
        completed_phases,
        diagnostics,
    }
}

/// Runs the complete target-neutral Syllog 0.1 executable pipeline.
///
/// Unlike [`compile`], which intentionally exposes front-end analysis to
/// editors and design tooling, this function rejects every construct that
/// cannot be represented by verified MIR. It therefore provides the contract
/// used by `syllog check`, `build`, and `run` before a backend is selected.
#[must_use]
pub fn compile_executable(file: impl Into<String>, source: &str) -> Compilation {
    let mut compilation = compile(file, source);
    if !compilation.success() {
        return compilation;
    }
    let file = compilation.file.clone();
    let (Some(ast), Some(symbols)) = (compilation.ast.as_ref(), compilation.symbols.as_ref())
    else {
        compilation.diagnostics.push(internal_pipeline_diagnostic(
            &file,
            "successful front-end compilation lost its AST or symbol table",
        ));
        return compilation;
    };

    compilation
        .completed_phases
        .push(CompilationPhase::HirLower);
    let hir = match lower_to_hir(ast, symbols) {
        Ok(hir) => hir,
        Err(diagnostics) => {
            compilation
                .diagnostics
                .extend(diagnostics.into_iter().map(|mut diagnostic| {
                    diagnostic.file.clone_from(&file);
                    CompilerDiagnostic {
                        phase: CompilationPhase::HirLower,
                        diagnostic,
                    }
                }));
            return compilation;
        }
    };

    compilation
        .completed_phases
        .push(CompilationPhase::AsyncLower);
    if let Err(error) = lower_async_state_machines(&hir) {
        let span = async_error_span(&hir, &error);
        compilation.diagnostics.push(CompilerDiagnostic {
            phase: CompilationPhase::AsyncLower,
            diagnostic: Diagnostic {
                code: "SYL3201".into(),
                severity: Severity::Error,
                message: error.to_string(),
                file,
                span,
            },
        });
        return compilation;
    }

    compilation
        .completed_phases
        .push(CompilationPhase::ExecutableCheck);
    let unsupported = validate_executable_subset(&file, &hir);
    if !unsupported.is_empty() {
        compilation
            .diagnostics
            .extend(
                unsupported
                    .into_iter()
                    .map(|diagnostic| CompilerDiagnostic {
                        phase: CompilationPhase::ExecutableCheck,
                        diagnostic,
                    }),
            );
        return compilation;
    }

    compilation
        .completed_phases
        .push(CompilationPhase::MirLower);
    match lower_to_mir(&hir) {
        Ok(_) => compilation
            .completed_phases
            .push(CompilationPhase::MirVerify),
        Err(diagnostics) => {
            compilation
                .diagnostics
                .extend(diagnostics.into_iter().map(|mut diagnostic| {
                    let phase = if diagnostic.code == "SYL3102" {
                        CompilationPhase::MirVerify
                    } else {
                        CompilationPhase::MirLower
                    };
                    diagnostic.file.clone_from(&file);
                    CompilerDiagnostic { phase, diagnostic }
                }));
        }
    }
    compilation
}

/// Runs the complete target-neutral Syllog 0.1 executable pipeline with
/// cooperative cancellation checkpoints.
///
/// Returns `Ok(None)` if `token.is_cancelled()` returns `true` at a checkpoint.
/// Returns `Ok(Some(compilation))` on completion or error (errors are in `compilation.diagnostics`).
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn compile_executable_cancellable(
    file: impl Into<String>,
    source: &str,
    token: &CancellationToken,
) -> Option<Compilation> {
    let mut compilation = compile_cancellable(file, source, token)?;
    if !compilation.success() {
        return Some(compilation);
    }
    if token.is_cancelled() {
        return None;
    }
    let file = compilation.file.clone();
    let (Some(ast), Some(symbols)) = (compilation.ast.as_ref(), compilation.symbols.as_ref())
    else {
        compilation.diagnostics.push(internal_pipeline_diagnostic(
            &file,
            "successful front-end compilation lost its AST or symbol table",
        ));
        return Some(compilation);
    };

    if token.is_cancelled() {
        return None;
    }
    compilation
        .completed_phases
        .push(CompilationPhase::HirLower);
    let hir = match lower_to_hir(ast, symbols) {
        Ok(hir) => hir,
        Err(diagnostics) => {
            compilation
                .diagnostics
                .extend(diagnostics.into_iter().map(|mut diagnostic| {
                    diagnostic.file.clone_from(&file);
                    CompilerDiagnostic {
                        phase: CompilationPhase::HirLower,
                        diagnostic,
                    }
                }));
            return Some(compilation);
        }
    };

    if token.is_cancelled() {
        return None;
    }
    compilation
        .completed_phases
        .push(CompilationPhase::AsyncLower);
    if let Err(error) = lower_async_state_machines(&hir) {
        let span = async_error_span(&hir, &error);
        compilation.diagnostics.push(CompilerDiagnostic {
            phase: CompilationPhase::AsyncLower,
            diagnostic: Diagnostic {
                code: "SYL3201".into(),
                severity: Severity::Error,
                message: error.to_string(),
                file: file.clone(),
                span,
            },
        });
        return Some(compilation);
    }

    if token.is_cancelled() {
        return None;
    }
    compilation
        .completed_phases
        .push(CompilationPhase::ExecutableCheck);
    let unsupported = validate_executable_subset(&file, &hir);
    if !unsupported.is_empty() {
        compilation
            .diagnostics
            .extend(
                unsupported
                    .into_iter()
                    .map(|diagnostic| CompilerDiagnostic {
                        phase: CompilationPhase::ExecutableCheck,
                        diagnostic,
                    }),
            );
        return Some(compilation);
    }

    if token.is_cancelled() {
        return None;
    }
    compilation
        .completed_phases
        .push(CompilationPhase::MirLower);
    match lower_to_mir(&hir) {
        Ok(_) => compilation
            .completed_phases
            .push(CompilationPhase::MirVerify),
        Err(diagnostics) => {
            compilation
                .diagnostics
                .extend(diagnostics.into_iter().map(|mut diagnostic| {
                    let phase = if diagnostic.code == "SYL3102" {
                        CompilationPhase::MirVerify
                    } else {
                        CompilationPhase::MirLower
                    };
                    diagnostic.file.clone_from(&file);
                    CompilerDiagnostic { phase, diagnostic }
                }));
        }
    }
    Some(compilation)
}

/// Runs parsing, configuration validation, resolution, and type checking with
/// cooperative cancellation checkpoints.
///
/// Returns `Ok(None)` if `token.is_cancelled()` returns `true` at a checkpoint.
/// Returns `Ok(Some(compilation))` on completion or error.
#[must_use]
fn compile_cancellable(
    file: impl Into<String>,
    source: &str,
    token: &CancellationToken,
) -> Option<Compilation> {
    if token.is_cancelled() {
        return None;
    }
    let file = file.into();
    let parsed = syllog_parser::check_syl(file.clone(), source);
    if token.is_cancelled() {
        return None;
    }
    let mut diagnostics: Vec<_> = parsed
        .diagnostics
        .into_iter()
        .map(|diagnostic| CompilerDiagnostic {
            phase: parser_phase(&diagnostic.code),
            diagnostic,
        })
        .collect();

    let Some(ast) = parsed.ast else {
        return Some(Compilation {
            file,
            ast: None,
            symbols: None,
            completed_phases: vec![CompilationPhase::Parse],
            diagnostics,
        });
    };
    if token.is_cancelled() {
        return None;
    }

    let analysis = syllog_semantic::analyze(&file, &ast);
    if token.is_cancelled() {
        return None;
    }
    diagnostics.extend(
        analysis
            .diagnostics
            .into_iter()
            .map(|diagnostic| CompilerDiagnostic {
                phase: semantic_phase(&diagnostic.code),
                diagnostic,
            }),
    );
    let effect_eligible = diagnostics
        .iter()
        .all(|diagnostic| diagnostic.severity != Severity::Error);
    let mut ran_effects = false;
    if effect_eligible {
        if token.is_cancelled() {
            return None;
        }
        match lower_to_hir(&ast, &analysis.symbols) {
            Ok(hir) => {
                ran_effects = true;
                if let Err(effect_errors) = analyze_effects(&hir) {
                    diagnostics.extend(effect_errors.into_iter().map(|error| CompilerDiagnostic {
                        phase: CompilationPhase::EffectCheck,
                        diagnostic: Diagnostic {
                            code: error.code.into(),
                            severity: Severity::Error,
                            message: error.message,
                            file: file.clone(),
                            span: error.span,
                        },
                    }));
                }
            }
            Err(hir_errors) => diagnostics.extend(hir_errors.into_iter().map(|mut diagnostic| {
                diagnostic.file.clone_from(&file);
                CompilerDiagnostic {
                    phase: CompilationPhase::TypeCheck,
                    diagnostic,
                }
            })),
        }
    }
    if token.is_cancelled() {
        return None;
    }
    let mut completed_phases = vec![
        CompilationPhase::Parse,
        CompilationPhase::Validate,
        CompilationPhase::Resolve,
        CompilationPhase::TypeCheck,
        CompilationPhase::Ownership,
    ];
    if ran_effects {
        completed_phases.push(CompilationPhase::EffectCheck);
    }
    Some(Compilation {
        file,
        ast: Some(ast),
        symbols: Some(analysis.symbols),
        completed_phases,
        diagnostics,
    })
}

fn internal_pipeline_diagnostic(file: &str, message: impl Into<String>) -> CompilerDiagnostic {
    CompilerDiagnostic {
        phase: CompilationPhase::HirLower,
        diagnostic: Diagnostic {
            code: "SYL3004".into(),
            severity: Severity::Error,
            message: message.into(),
            file: file.into(),
            span: syllog_parser::Span::default(),
        },
    }
}

fn async_error_span(hir: &hir::HirProgram, error: &AsyncLowerError) -> syllog_parser::Span {
    let function = match error {
        AsyncLowerError::BorrowAcrossAwait { function, .. } => Some(*function),
        AsyncLowerError::Verification(_) => None,
    };
    function
        .and_then(|function| {
            hir.modules
                .iter()
                .flat_map(|module| &module.definitions)
                .find(|definition| {
                    definition.id.module.0 == function.module
                        && definition.id.index == function.index
                })
                .map(|definition| definition.span)
        })
        .unwrap_or_default()
}

fn parser_phase(code: &str) -> CompilationPhase {
    if code.starts_with("SYL0") {
        CompilationPhase::Parse
    } else {
        CompilationPhase::Validate
    }
}

fn semantic_phase(code: &str) -> CompilationPhase {
    if matches!(code, "SYL2001" | "SYL2002" | "SYL2003" | "SYL2004") {
        CompilationPhase::Resolve
    } else if code.starts_with("SYL26") {
        CompilationPhase::Ownership
    } else {
        CompilationPhase::TypeCheck
    }
}

/// Renders diagnostics with source lines and primary carets for a terminal.
#[must_use]
pub fn render_human(source: &str, diagnostics: &[CompilerDiagnostic]) -> String {
    let lines: Vec<_> = source.lines().collect();
    let mut rendered = String::new();
    for (index, diagnostic) in diagnostics.iter().enumerate() {
        if index > 0 {
            rendered.push('\n');
        }
        let severity = match diagnostic.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
        };
        writeln!(
            rendered,
            "{severity}[{}]: {}\n --> {}:{}:{}",
            diagnostic.code,
            diagnostic.message,
            diagnostic.file,
            diagnostic.span.line,
            diagnostic.span.column
        )
        .expect("writing to a String cannot fail");

        if let Some(line) = diagnostic
            .span
            .line
            .checked_sub(1)
            .and_then(|line| lines.get(line))
        {
            let line_number = diagnostic.span.line;
            let gutter_width = line_number.to_string().len();
            writeln!(rendered, "{line_number:>gutter_width$} | {line}")
                .expect("writing to a String cannot fail");
            let indentation = diagnostic.span.column.saturating_sub(1);
            let available = line.chars().count().saturating_sub(indentation);
            let requested = if diagnostic.span.line == diagnostic.span.end_line {
                diagnostic
                    .span
                    .end_column
                    .saturating_sub(diagnostic.span.column)
            } else {
                available
            };
            let caret_count = requested.max(1).min(available.max(1));
            writeln!(
                rendered,
                "{:>gutter_width$} | {}{}",
                "",
                " ".repeat(indentation),
                "^".repeat(caret_count)
            )
            .expect("writing to a String cannot fail");
        }
        writeln!(rendered, " = phase: {}", diagnostic.phase)
            .expect("writing to a String cannot fail");
    }
    rendered
}

/// Zero-based UTF-8 source position for editor integration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorPosition {
    /// Zero-based line.
    pub line: usize,
    /// Zero-based UTF-8 column.
    pub column: usize,
    /// Zero-based UTF-8 byte offset.
    pub byte: usize,
}

/// Half-open editor source range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorRange {
    /// Inclusive start.
    pub start: EditorPosition,
    /// Exclusive end.
    pub end: EditorPosition,
}

/// One editor-facing diagnostic.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorDiagnostic {
    /// Stable diagnostic code.
    pub code: String,
    /// Lowercase severity.
    pub severity: String,
    /// Human-readable message without terminal decoration.
    pub message: String,
    /// Logical source filename.
    pub file: String,
    /// Emitting compiler phase.
    pub phase: CompilationPhase,
    /// Zero-based half-open source range.
    pub range: EditorRange,
}

/// Versioned editor-facing compilation report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EditorReport {
    /// Schema version.
    pub schema_version: u32,
    /// Whether compilation succeeded.
    pub success: bool,
    /// Attempted compiler phases.
    pub completed_phases: Vec<CompilationPhase>,
    /// Machine-readable diagnostics only; AST and symbols are intentionally absent.
    pub diagnostics: Vec<EditorDiagnostic>,
}

impl From<&Compilation> for EditorReport {
    fn from(compilation: &Compilation) -> Self {
        Self {
            schema_version: 1,
            success: compilation.success(),
            completed_phases: compilation.completed_phases.clone(),
            diagnostics: compilation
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
}
