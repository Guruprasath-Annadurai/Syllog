//! Source-level affine ownership, lexical borrowing, and region checks.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use syllog_parser::{
    Ast, Block, Diagnostic, Expr, ExprKind, FunctionNode, Item, Literal, MatchArm, Pattern,
    PatternKind, Severity, Span, StatementKind, TypeKind, TypeNode,
};

/// Observable ownership state used by diagnostics and tooling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OwnershipState {
    /// Value may be moved, read, or borrowed.
    Available,
    /// Affine value has been consumed.
    Moved,
    /// One or more shared references are live.
    SharedBorrowed(u32),
    /// One exclusive mutable reference is live.
    MutBorrowed,
}

/// Result of the ownership and region pass.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnershipAnalysis {
    /// Deterministically ordered ownership diagnostics.
    pub diagnostics: Vec<Diagnostic>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Parameter,
    Local,
}

#[derive(Debug, Clone)]
struct Variable {
    state: OwnershipState,
    copy: bool,
    origin: Origin,
    ty: Option<TypeNode>,
    moved_fields: BTreeSet<Vec<String>>,
    borrow: Option<(PlacePath, bool)>,
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PlacePath {
    root: String,
    projections: Vec<String>,
}

impl PlacePath {
    fn overlaps(&self, other: &Self) -> bool {
        self.root == other.root
            && (self.projections.starts_with(&other.projections)
                || other.projections.starts_with(&self.projections))
    }

    fn display(&self) -> String {
        if self.projections.is_empty() {
            self.root.clone()
        } else {
            format!("{}.{}", self.root, self.projections.join("."))
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum UseMode {
    Consume,
    Read,
}

/// Checks every function for affine moves, aliasing, and escaping references.
#[must_use]
pub fn analyze_ownership(file: &str, ast: &Ast) -> OwnershipAnalysis {
    let mut diagnostics = Vec::new();
    let structs = ast
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Struct(node) => Some((
                node.name.clone(),
                node.fields
                    .iter()
                    .map(|field| (field.name.clone(), field.ty.clone()))
                    .collect(),
            )),
            _ => None,
        })
        .collect::<BTreeMap<String, BTreeMap<String, TypeNode>>>();
    let enums = ast
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Enum(node) => Some((
                node.name.clone(),
                node.variants
                    .iter()
                    .map(|variant| (variant.name.clone(), variant.fields.clone()))
                    .collect(),
            )),
            _ => None,
        })
        .collect::<BTreeMap<String, BTreeMap<String, Vec<TypeNode>>>>();
    for item in &ast.items {
        if let Item::Function(function) = item {
            FunctionChecker::new(file, function, &structs, &enums, &mut diagnostics).check();
        }
    }
    OwnershipAnalysis { diagnostics }
}

struct FunctionChecker<'a> {
    file: &'a str,
    function: &'a FunctionNode,
    diagnostics: &'a mut Vec<Diagnostic>,
    structs: &'a BTreeMap<String, BTreeMap<String, TypeNode>>,
    enums: &'a BTreeMap<String, BTreeMap<String, Vec<TypeNode>>>,
    variables: BTreeMap<String, Variable>,
    hidden_loans: Vec<(PlacePath, bool)>,
}

impl<'a> FunctionChecker<'a> {
    fn new(
        file: &'a str,
        function: &'a FunctionNode,
        structs: &'a BTreeMap<String, BTreeMap<String, TypeNode>>,
        enums: &'a BTreeMap<String, BTreeMap<String, Vec<TypeNode>>>,
        diagnostics: &'a mut Vec<Diagnostic>,
    ) -> Self {
        let variables = function
            .parameters
            .iter()
            .map(|parameter| {
                (
                    parameter.name.clone(),
                    Variable {
                        state: OwnershipState::Available,
                        copy: type_is_copy(&parameter.ty),
                        origin: Origin::Parameter,
                        ty: Some(parameter.ty.clone()),
                        moved_fields: BTreeSet::new(),
                        borrow: None,
                    },
                )
            })
            .collect();
        Self {
            file,
            function,
            diagnostics,
            structs,
            enums,
            variables,
            hidden_loans: Vec::new(),
        }
    }

    fn check(mut self) {
        self.check_signature_regions();
        self.check_block(&self.function.body);
    }

    fn check_signature_regions(&mut self) {
        let Some(TypeNode {
            kind:
                TypeKind::Reference {
                    lifetime: result_region,
                    ..
                },
            span,
        }) = self.function.return_type.as_ref()
        else {
            return;
        };
        let sources = self
            .function
            .parameters
            .iter()
            .filter_map(|parameter| match &parameter.ty.kind {
                TypeKind::Reference { lifetime, .. } => Some(lifetime.as_deref()),
                _ => None,
            })
            .collect::<Vec<_>>();
        let valid = match result_region.as_deref() {
            Some(region) => sources.contains(&Some(region)),
            None => sources.len() == 1,
        };
        if !valid {
            self.error(
                "SYL2604",
                "returned reference lifetime is not tied to exactly one input reference",
                *span,
            );
        }
    }

    fn check_block(&mut self, block: &Block) {
        let mut shadowed = BTreeMap::<String, Option<Variable>>::new();
        let hidden_loans_start = self.hidden_loans.len();
        let last_uses = block_last_uses(block);
        for (index, statement) in block.statements.iter().enumerate() {
            match &statement.kind {
                StatementKind::Let { name, ty, value } => {
                    self.check_expr(value, UseMode::Consume);
                    let borrow = borrow_target(value);
                    let inferred_ty = ty
                        .clone()
                        .or_else(|| expression_type(value, &self.variables, self.structs));
                    let copy = inferred_ty
                        .as_ref()
                        .map_or_else(|| expression_is_copy(value, &self.variables), type_is_copy);
                    if !shadowed.contains_key(name) {
                        let previous = self.variables.get(name).cloned();
                        self.preserve_hidden_loan(previous.as_ref());
                        shadowed.insert(name.clone(), previous);
                    }
                    self.release_borrow(name);
                    self.variables.insert(
                        name.clone(),
                        Variable {
                            state: OwnershipState::Available,
                            copy,
                            origin: Origin::Local,
                            ty: inferred_ty,
                            moved_fields: BTreeSet::new(),
                            borrow,
                        },
                    );
                }
                StatementKind::Return(value) => {
                    if let Some(value) = value {
                        self.check_return_escape(value);
                        self.check_expr(value, UseMode::Consume);
                    }
                }
                StatementKind::Expression(expression) => {
                    self.check_expr(expression, UseMode::Consume);
                }
            }
            let ending = self
                .variables
                .iter()
                .filter(|(name, variable)| {
                    variable.borrow.is_some()
                        && last_uses.get(*name).copied().unwrap_or(index) <= index
                })
                .map(|(name, _)| name.clone())
                .collect::<Vec<_>>();
            for name in ending {
                self.release_borrow(&name);
            }
        }
        for (name, previous) in shadowed {
            self.release_borrow(&name);
            match previous {
                Some(variable) => {
                    self.variables.insert(name, variable);
                }
                None => {
                    self.variables.remove(&name);
                }
            }
        }
        self.hidden_loans.truncate(hidden_loans_start);
    }

    fn check_expr(&mut self, expression: &Expr, mode: UseMode) {
        match &expression.kind {
            ExprKind::Borrow { mutable, operand } => self.borrow(operand, *mutable),
            ExprKind::Path(path) if path.len() == 1 => self.use_place(
                &PlacePath {
                    root: path[0].clone(),
                    projections: Vec::new(),
                },
                mode,
                expression.span,
            ),
            ExprKind::Literal(Literal::Identifier(name)) => self.use_place(
                &PlacePath {
                    root: name.clone(),
                    projections: Vec::new(),
                },
                mode,
                expression.span,
            ),
            ExprKind::Array(items) => {
                for item in items {
                    self.check_expr(item, UseMode::Consume);
                }
            }
            ExprKind::Call { callee, arguments } => {
                self.check_expr(callee, UseMode::Read);
                for argument in arguments {
                    self.check_expr(&argument.value, UseMode::Consume);
                }
            }
            ExprKind::Field { .. } => {
                if let Some(place) = place_path(expression) {
                    self.use_place(&place, mode, expression.span);
                }
            }
            ExprKind::Unary { operand, .. } => self.check_expr(operand, mode),
            ExprKind::Await(operand) => {
                let before = self.borrowed_targets();
                let direct = expression_borrow_targets(operand)
                    .into_iter()
                    .map(|place| place.display());
                self.check_expr(operand, mode);
                let after = self.borrowed_targets();
                for name in before
                    .into_iter()
                    .chain(direct)
                    .chain(after)
                    .collect::<std::collections::BTreeSet<_>>()
                {
                    self.error(
                        "SYL2606",
                        format!(
                            "borrow of '{name}' crosses an await suspension; move owned data into the task or end the borrow first"
                        ),
                        expression.span,
                    );
                }
            }
            ExprKind::Binary { left, right, .. } => {
                self.check_expr(left, UseMode::Read);
                self.check_expr(right, UseMode::Read);
            }
            ExprKind::Match { value, arms } => {
                let value_ty = expression_type(value, &self.variables, self.structs);
                self.check_expr(value, UseMode::Consume);
                self.check_match_arms(arms, value_ty.as_ref());
            }
            ExprKind::Block(block) => self.check_block(block),
            ExprKind::Literal(_) | ExprKind::Path(_) => {}
        }
    }

    fn check_match_arms(&mut self, arms: &[MatchArm], value_ty: Option<&TypeNode>) {
        let before = self.variables.clone();
        let mut branches = Vec::new();
        for arm in arms {
            self.variables = before.clone();
            let hidden_loans_start = self.hidden_loans.len();
            let mut pattern_shadowed = BTreeMap::new();
            self.install_pattern_bindings(&arm.pattern, value_ty, &mut pattern_shadowed);
            if let Some(guard) = &arm.guard {
                self.check_expr(guard, UseMode::Read);
            }
            self.check_expr(&arm.body, UseMode::Consume);
            for (name, previous) in pattern_shadowed {
                self.release_borrow(&name);
                match previous {
                    Some(variable) => {
                        self.variables.insert(name, variable);
                    }
                    None => {
                        self.variables.remove(&name);
                    }
                }
            }
            self.hidden_loans.truncate(hidden_loans_start);
            branches.push(self.variables.clone());
        }
        self.variables = before;
        for (name, variable) in &mut self.variables {
            let states = branches
                .iter()
                .filter_map(|branch| branch.get(name).map(|value| value.state))
                .collect::<Vec<_>>();
            if states.contains(&OwnershipState::Moved) {
                variable.state = OwnershipState::Moved;
            } else if states.contains(&OwnershipState::MutBorrowed) {
                variable.state = OwnershipState::MutBorrowed;
            } else {
                let shared = states
                    .iter()
                    .filter_map(|state| match state {
                        OwnershipState::SharedBorrowed(count) => Some(*count),
                        _ => None,
                    })
                    .max()
                    .unwrap_or(0);
                variable.state = if shared == 0 {
                    OwnershipState::Available
                } else {
                    OwnershipState::SharedBorrowed(shared)
                };
            }
            variable.moved_fields = branches
                .iter()
                .filter_map(|branch| branch.get(name))
                .flat_map(|value| value.moved_fields.iter().cloned())
                .collect();
        }
    }

    fn install_pattern_bindings(
        &mut self,
        pattern: &Pattern,
        expected: Option<&TypeNode>,
        shadowed: &mut BTreeMap<String, Option<Variable>>,
    ) {
        match &pattern.kind {
            PatternKind::Path(path) if path.len() == 1 => {
                let name = path[0].clone();
                if !shadowed.contains_key(&name) {
                    let previous = self.variables.get(&name).cloned();
                    self.preserve_hidden_loan(previous.as_ref());
                    shadowed.insert(name.clone(), previous);
                }
                let ty = expected.cloned();
                self.release_borrow(&name);
                self.variables.insert(
                    name,
                    Variable {
                        state: OwnershipState::Available,
                        copy: ty.as_ref().is_some_and(type_is_copy),
                        origin: Origin::Local,
                        ty,
                        moved_fields: BTreeSet::new(),
                        borrow: None,
                    },
                );
            }
            PatternKind::Constructor { path, fields } => {
                let payload = self.pattern_payload_types(expected, path);
                for (index, field) in fields.iter().enumerate() {
                    self.install_pattern_bindings(field, payload.get(index), shadowed);
                }
            }
            PatternKind::Wildcard | PatternKind::Literal(_) | PatternKind::Path(_) => {}
        }
    }

    fn pattern_payload_types(&self, expected: Option<&TypeNode>, path: &[String]) -> Vec<TypeNode> {
        let Some(TypeNode {
            kind:
                TypeKind::Path {
                    segments,
                    arguments,
                },
            ..
        }) = expected
        else {
            return Vec::new();
        };
        let Some(variant) = path.last().map(String::as_str) else {
            return Vec::new();
        };
        let Some(type_name) = segments.last().map(String::as_str) else {
            return Vec::new();
        };
        match (type_name, variant) {
            ("Option", "some") if arguments.len() == 1 => vec![arguments[0].clone()],
            ("Option", "none") => Vec::new(),
            ("Result", "ok") if arguments.len() == 2 => vec![arguments[0].clone()],
            ("Result", "err") if arguments.len() == 2 => vec![arguments[1].clone()],
            _ => self
                .enums
                .get(type_name)
                .and_then(|variants| variants.get(variant))
                .cloned()
                .unwrap_or_default(),
        }
    }

    fn use_place(&mut self, place: &PlacePath, mode: UseMode, span: Span) {
        let Some(variable) = self.variables.get(&place.root).cloned() else {
            return;
        };
        let unavailable = variable.state == OwnershipState::Moved
            || variable.moved_fields.iter().any(|moved| {
                moved.starts_with(&place.projections) || place.projections.starts_with(moved)
            });
        if unavailable {
            self.error(
                "SYL2602",
                format!(
                    "use of moved or partially moved value '{}'",
                    place.display()
                ),
                span,
            );
            return;
        }
        let copy = self.place_is_copy(place, &variable);
        if mode == UseMode::Consume && !copy {
            if self
                .active_loans()
                .iter()
                .any(|(target, _)| target.overlaps(place))
            {
                self.error(
                    "SYL2605",
                    format!("cannot move '{}' while it is borrowed", place.display()),
                    span,
                );
            } else if let Some(current) = self.variables.get_mut(&place.root) {
                if place.projections.is_empty() {
                    current.state = OwnershipState::Moved;
                } else {
                    current.moved_fields.insert(place.projections.clone());
                }
            }
        }
    }

    fn borrow(&mut self, operand: &Expr, mutable: bool) {
        let Some(place) = place_path(operand) else {
            return;
        };
        let Some(variable) = self.variables.get(&place.root).cloned() else {
            return;
        };
        let moved = variable.state == OwnershipState::Moved
            || variable.moved_fields.iter().any(|path| {
                path.starts_with(&place.projections) || place.projections.starts_with(path)
            });
        if moved {
            self.error(
                "SYL2602",
                format!("cannot borrow moved value '{}'", place.display()),
                operand.span,
            );
            return;
        }
        if self
            .active_loans()
            .iter()
            .any(|(target, existing_mutable)| {
                target.overlaps(&place) && (mutable || *existing_mutable)
            })
        {
            self.error(
                "SYL2603",
                format!(
                    "borrow of '{}' conflicts with an overlapping borrow",
                    place.display()
                ),
                operand.span,
            );
        }
    }

    fn release_borrow(&mut self, binding: &str) {
        let borrow = self
            .variables
            .get(binding)
            .and_then(|value| value.borrow.clone());
        let Some((_target, _mutable)) = borrow else {
            return;
        };
        if let Some(binding) = self.variables.get_mut(binding) {
            binding.borrow = None;
        }
    }

    fn borrowed_targets(&self) -> Vec<String> {
        self.active_loans()
            .into_iter()
            .map(|(place, _)| place.display())
            .collect()
    }

    fn active_loans(&self) -> Vec<(&PlacePath, bool)> {
        self.variables
            .values()
            .filter_map(|variable| {
                variable
                    .borrow
                    .as_ref()
                    .map(|(place, mutable)| (place, *mutable))
            })
            .chain(
                self.hidden_loans
                    .iter()
                    .map(|(place, mutable)| (place, *mutable)),
            )
            .collect()
    }

    fn preserve_hidden_loan(&mut self, variable: Option<&Variable>) {
        if let Some((place, mutable)) = variable.and_then(|value| value.borrow.as_ref()) {
            self.hidden_loans.push((place.clone(), *mutable));
        }
    }

    fn place_is_copy(&self, place: &PlacePath, variable: &Variable) -> bool {
        if place.projections.is_empty() {
            return variable.copy;
        }
        projected_type(variable.ty.as_ref(), &place.projections, self.structs)
            .is_some_and(type_is_copy)
    }

    fn check_return_escape(&mut self, expression: &Expr) {
        let target = match &expression.kind {
            ExprKind::Borrow { operand, .. } => place_path(operand),
            ExprKind::Path(path) if path.len() == 1 => self
                .variables
                .get(&path[0])
                .and_then(|variable| variable.borrow.as_ref().map(|borrow| borrow.0.clone())),
            _ => None,
        };
        if let Some(target) = target
            && self
                .variables
                .get(&target.root)
                .is_some_and(|variable| variable.origin == Origin::Local)
        {
            self.error(
                "SYL2604",
                format!(
                    "reference to local '{}' escapes its region",
                    target.display()
                ),
                expression.span,
            );
        }
    }

    fn error(&mut self, code: &str, message: impl Into<String>, span: Span) {
        self.diagnostics.push(Diagnostic {
            code: code.into(),
            severity: Severity::Error,
            message: message.into(),
            file: self.file.into(),
            span,
        });
    }
}

fn place_path(expression: &Expr) -> Option<PlacePath> {
    match &expression.kind {
        ExprKind::Path(path) if path.len() == 1 => Some(PlacePath {
            root: path[0].clone(),
            projections: Vec::new(),
        }),
        ExprKind::Literal(Literal::Identifier(name)) => Some(PlacePath {
            root: name.clone(),
            projections: Vec::new(),
        }),
        ExprKind::Field { base, name } => {
            let mut place = place_path(base)?;
            place.projections.push(name.clone());
            Some(place)
        }
        _ => None,
    }
}

fn borrow_target(expression: &Expr) -> Option<(PlacePath, bool)> {
    match &expression.kind {
        ExprKind::Borrow { mutable, operand } => place_path(operand).map(|place| (place, *mutable)),
        _ => None,
    }
}

fn type_is_copy(ty: &TypeNode) -> bool {
    match &ty.kind {
        TypeKind::Reference { mutable, .. } => !mutable,
        TypeKind::Tuple(items) => items.iter().all(type_is_copy),
        TypeKind::Path {
            segments,
            arguments,
        } if segments.len() == 1 && arguments.is_empty() => {
            let name = segments[0].as_str();
            matches!(name, "Bool" | "Char" | "Duration" | "Size" | "Str")
                || name
                    .strip_prefix(['I', 'U', 'F'])
                    .is_some_and(|width| width.chars().all(|character| character.is_ascii_digit()))
        }
        TypeKind::Array(_) | TypeKind::Path { .. } => false,
    }
}

fn expression_is_copy(expression: &Expr, variables: &BTreeMap<String, Variable>) -> bool {
    match &expression.kind {
        ExprKind::Literal(Literal::String(_)) | ExprKind::Array(_) => false,
        ExprKind::Borrow { mutable, .. } => !mutable,
        ExprKind::Path(path) if path.len() == 1 => {
            variables.get(&path[0]).is_none_or(|variable| variable.copy)
        }
        ExprKind::Literal(Literal::Identifier(name)) => {
            variables.get(name).is_none_or(|variable| variable.copy)
        }
        _ => true,
    }
}

fn expression_type(
    expression: &Expr,
    variables: &BTreeMap<String, Variable>,
    structs: &BTreeMap<String, BTreeMap<String, TypeNode>>,
) -> Option<TypeNode> {
    match &expression.kind {
        ExprKind::Path(path) if path.len() == 1 => variables.get(&path[0])?.ty.clone(),
        ExprKind::Literal(Literal::Identifier(name)) => variables.get(name)?.ty.clone(),
        ExprKind::Field { .. } => {
            let place = place_path(expression)?;
            let variable = variables.get(&place.root)?;
            projected_type(variable.ty.as_ref(), &place.projections, structs).cloned()
        }
        ExprKind::Borrow { mutable, operand } => Some(TypeNode {
            kind: TypeKind::Reference {
                lifetime: None,
                mutable: *mutable,
                inner: Box::new(expression_type(operand, variables, structs)?),
            },
            span: expression.span,
        }),
        _ => None,
    }
}

fn projected_type<'a>(
    root: Option<&'a TypeNode>,
    projections: &[String],
    structs: &'a BTreeMap<String, BTreeMap<String, TypeNode>>,
) -> Option<&'a TypeNode> {
    let mut current = root?;
    for field in projections {
        let TypeKind::Path {
            segments,
            arguments,
        } = &current.kind
        else {
            return None;
        };
        if segments.len() != 1 || !arguments.is_empty() {
            return None;
        }
        current = structs.get(&segments[0])?.get(field)?;
    }
    Some(current)
}

fn expression_borrow_targets(expression: &Expr) -> BTreeSet<PlacePath> {
    let mut targets = BTreeSet::new();
    collect_borrow_targets(expression, &mut targets);
    targets
}

fn collect_borrow_targets(expression: &Expr, targets: &mut BTreeSet<PlacePath>) {
    match &expression.kind {
        ExprKind::Borrow { operand, .. } => {
            if let Some(place) = place_path(operand) {
                targets.insert(place);
            }
            collect_borrow_targets(operand, targets);
        }
        ExprKind::Await(operand) | ExprKind::Unary { operand, .. } => {
            collect_borrow_targets(operand, targets);
        }
        ExprKind::Field { base, .. } => collect_borrow_targets(base, targets),
        ExprKind::Array(items) => {
            for item in items {
                collect_borrow_targets(item, targets);
            }
        }
        ExprKind::Call { callee, arguments } => {
            collect_borrow_targets(callee, targets);
            for argument in arguments {
                collect_borrow_targets(&argument.value, targets);
            }
        }
        ExprKind::Binary { left, right, .. } => {
            collect_borrow_targets(left, targets);
            collect_borrow_targets(right, targets);
        }
        ExprKind::Match { value, arms } => {
            collect_borrow_targets(value, targets);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    collect_borrow_targets(guard, targets);
                }
                collect_borrow_targets(&arm.body, targets);
            }
        }
        ExprKind::Block(block) => {
            for statement in &block.statements {
                let expression = match &statement.kind {
                    StatementKind::Let { value, .. } | StatementKind::Expression(value) => {
                        Some(value)
                    }
                    StatementKind::Return(value) => value.as_ref(),
                };
                if let Some(expression) = expression {
                    collect_borrow_targets(expression, targets);
                }
            }
        }
        ExprKind::Literal(_) | ExprKind::Path(_) => {}
    }
}

fn block_last_uses(block: &Block) -> BTreeMap<String, usize> {
    let mut uses = BTreeMap::new();
    for (index, statement) in block.statements.iter().enumerate() {
        let expression = match &statement.kind {
            StatementKind::Let { value, .. } | StatementKind::Expression(value) => Some(value),
            StatementKind::Return(value) => value.as_ref(),
        };
        if let Some(expression) = expression {
            collect_uses(expression, index, &mut uses);
        }
    }
    uses
}

fn collect_uses(expression: &Expr, index: usize, uses: &mut BTreeMap<String, usize>) {
    if let Some(place) = place_path(expression) {
        uses.insert(place.root, index);
    }
    match &expression.kind {
        ExprKind::Borrow { operand, .. }
        | ExprKind::Await(operand)
        | ExprKind::Unary { operand, .. }
        | ExprKind::Field { base: operand, .. } => collect_uses(operand, index, uses),
        ExprKind::Array(items) => {
            for item in items {
                collect_uses(item, index, uses);
            }
        }
        ExprKind::Call { callee, arguments } => {
            collect_uses(callee, index, uses);
            for argument in arguments {
                collect_uses(&argument.value, index, uses);
            }
        }
        ExprKind::Binary { left, right, .. } => {
            collect_uses(left, index, uses);
            collect_uses(right, index, uses);
        }
        ExprKind::Match { value, arms } => {
            collect_uses(value, index, uses);
            for arm in arms {
                if let Some(guard) = &arm.guard {
                    collect_uses(guard, index, uses);
                }
                collect_uses(&arm.body, index, uses);
            }
        }
        ExprKind::Block(block) => {
            for name in block_last_uses(block).keys() {
                uses.insert(name.clone(), index);
            }
        }
        ExprKind::Literal(_) | ExprKind::Path(_) => {}
    }
}
