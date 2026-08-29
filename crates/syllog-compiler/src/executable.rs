//! Closed Syllog 0.1 executable-profile validation.
//!
//! The front end intentionally parses more of the evolving language than both
//! reference execution engines can implement identically. This gate prevents
//! those design-level constructs from being mistaken for executable Syllog.

use syllog_parser::{Diagnostic, Literal, Severity, Span};
use syllog_semantic::{PrimitiveType, ResolvedType};

use crate::hir::{HirDefinitionKind, HirExprKind, HirPattern, HirProgram, HirStatement};

/// Rejects HIR outside the interpreter/Wasm-equivalent Syllog 0.1 profile.
#[must_use]
pub fn validate_executable_subset(file: &str, program: &HirProgram) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for definition in program
        .modules
        .iter()
        .flat_map(|module| &module.definitions)
    {
        let function = match &definition.kind {
            HirDefinitionKind::Function(function) => function,
            HirDefinitionKind::Agent
            | HirDefinitionKind::Pipeline(_)
            | HirDefinitionKind::SafetyBound => {
                unsupported(
                    &mut diagnostics,
                    file,
                    definition.span,
                    "agent, pipeline, and safety-bound declarations have no 0.1 runtime lowering",
                );
                continue;
            }
            HirDefinitionKind::State { .. } => {
                unsupported(
                    &mut diagnostics,
                    file,
                    definition.span,
                    "reactive state declarations have no 0.1 runtime lowering",
                );
                continue;
            }
            HirDefinitionKind::Struct { .. } | HirDefinitionKind::Enum { .. } => continue,
        };
        if function.asynchronous {
            unsupported(
                &mut diagnostics,
                file,
                definition.span,
                "async functions are prototype metadata in 0.1 and are not executable",
            );
            continue;
        }
        for parameter in &function.parameters {
            validate_type(&parameter.ty, parameter.span, file, &mut diagnostics);
        }
        validate_type(&function.result, definition.span, file, &mut diagnostics);
        for statement in &function.body.statements {
            match statement {
                HirStatement::Let { ty, value, .. } => {
                    validate_type(ty, value.span, file, &mut diagnostics);
                    validate_expression(value, file, &mut diagnostics);
                }
                HirStatement::Return(value) => {
                    if let Some(value) = value {
                        validate_expression(value, file, &mut diagnostics);
                    }
                }
                HirStatement::Expression(value) => {
                    validate_expression(value, file, &mut diagnostics);
                }
            }
        }
    }
    diagnostics.sort_by_key(|diagnostic| {
        (
            diagnostic.file.clone(),
            diagnostic.span.start,
            diagnostic.code.clone(),
            diagnostic.message.clone(),
        )
    });
    diagnostics.dedup_by(|left, right| {
        left.file == right.file
            && left.span == right.span
            && left.code == right.code
            && left.message == right.message
    });
    diagnostics
}

fn validate_type(ty: &ResolvedType, span: Span, file: &str, diagnostics: &mut Vec<Diagnostic>) {
    let reason = match ty {
        ResolvedType::Unit
        | ResolvedType::Primitive(PrimitiveType::Bool)
        | ResolvedType::Enum(_) => None,
        ResolvedType::Primitive(PrimitiveType::Signed(width)) if width == "I64" => None,
        ResolvedType::Primitive(PrimitiveType::Unsigned(width)) if width == "U64" => None,
        ResolvedType::Reference { .. } => {
            Some("reference values do not yet have equivalent interpreter and Wasm semantics")
        }
        ResolvedType::Primitive(PrimitiveType::String | PrimitiveType::Str) => {
            Some("string values are not yet supported by the Wasm executable ABI")
        }
        ResolvedType::Primitive(_)
        | ResolvedType::Struct(_)
        | ResolvedType::State(_)
        | ResolvedType::Option(_)
        | ResolvedType::Result(_, _)
        | ResolvedType::Array(_)
        | ResolvedType::Tuple(_)
        | ResolvedType::Function(_, _)
        | ResolvedType::Unknown
        | ResolvedType::Error
        | ResolvedType::IntegerLiteral
        | ResolvedType::FloatLiteral => {
            Some("type is outside the closed Syllog 0.1 executable profile")
        }
    };
    if let Some(reason) = reason {
        unsupported(diagnostics, file, span, reason);
    }
}

fn validate_expression(
    expression: &crate::hir::TypedExpr,
    file: &str,
    diagnostics: &mut Vec<Diagnostic>,
) {
    expression.walk(&mut |expression| {
        let reason = match &expression.kind {
            HirExprKind::Borrow { .. } => {
                Some("reference values do not yet have equivalent interpreter and Wasm semantics")
            }
            HirExprKind::Await(_) => Some("await has no executable 0.1 suspension semantics"),
            HirExprKind::Literal(Literal::String(_)) => {
                Some("string values are not yet supported by the Wasm executable ABI")
            }
            HirExprKind::Literal(Literal::Float(_) | Literal::Identifier(_)) => {
                Some("literal is outside the closed Syllog 0.1 executable profile")
            }
            HirExprKind::Array(_) => Some("array expressions are not executable in Syllog 0.1"),
            HirExprKind::Field { .. } => Some("field expressions are not executable in Syllog 0.1"),
            HirExprKind::Unary { .. } => Some("unary expressions are not executable in Syllog 0.1"),
            HirExprKind::Block(_) => {
                Some("nested block expressions are not executable in Syllog 0.1")
            }
            HirExprKind::Match { arms, .. }
                if arms.iter().any(|arm| {
                    arm.guard.is_some() || pattern_binds_or_destructures(&arm.pattern)
                }) =>
            {
                Some("guarded or payload-destructuring matches are not executable in Syllog 0.1")
            }
            HirExprKind::Literal(_)
            | HirExprKind::Reference { .. }
            | HirExprKind::Call { .. }
            | HirExprKind::Binary { .. }
            | HirExprKind::Match { .. } => None,
        };
        if let Some(reason) = reason {
            unsupported(diagnostics, file, expression.span, reason);
        }
    });
}

fn pattern_binds_or_destructures(pattern: &HirPattern) -> bool {
    match pattern {
        HirPattern::Binding { .. } => true,
        HirPattern::Variant { fields, .. } => !fields.is_empty(),
        HirPattern::Wildcard | HirPattern::Literal(_) => false,
    }
}

fn unsupported(diagnostics: &mut Vec<Diagnostic>, file: &str, span: Span, reason: &str) {
    diagnostics.push(Diagnostic {
        code: "SYL3003".into(),
        severity: Severity::Error,
        message: format!("{reason}; the construct was parsed but is not executable"),
        file: file.into(),
        span,
    });
}
