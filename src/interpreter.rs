use crate::ast::*;
use crate::environment::Environment;
use crate::span::Span;
use crate::value::Value;
use std::cell::RefCell;
use std::io::Write;
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub struct RuntimeError {
    pub message: String,
    pub span: Span,
}

impl RuntimeError {
    fn new(message: impl Into<String>, span: Span) -> Self {
        RuntimeError {
            message: message.into(),
            span,
        }
    }
}

type RResult<T> = Result<T, RuntimeError>;

/// Signals how a block finished: either it ran to completion (`Normal`),
/// or a `return` was hit and needs to propagate up through any enclosing
/// blocks/if-statements to the function call boundary.
enum Flow {
    Normal,
    Return(Value),
}

pub struct Interpreter {
    globals: Rc<RefCell<Environment>>,
    out: Box<dyn Write>,
}

impl Interpreter {
    pub fn new(out: Box<dyn Write>) -> Self {
        let globals = Environment::new_global();
        globals
            .borrow_mut()
            .define("print".to_string(), Value::Builtin("print"));
        Interpreter { globals, out }
    }

    /// Runs a whole program: registers every top-level function, executes
    /// top-level `let`s in order, then calls `main()` if one was declared.
    /// Returns `main`'s return value, or `Unit` if there's no `main`.
    pub fn run(&mut self, program: &Program) -> RResult<Value> {
        // Pass 1: register all functions first so they can call each
        // other regardless of declaration order.
        for item in &program.items {
            if let Item::Function(f) = item {
                self.globals
                    .borrow_mut()
                    .define(f.name.clone(), Value::Function(Rc::new(f.clone())));
            }
        }

        // Pass 2: evaluate top-level `let`s in source order.
        for item in &program.items {
            if let Item::Let(decl) = item {
                let value = self.eval_expr(&decl.value, &self.globals.clone())?;
                self.globals.borrow_mut().define(decl.name.clone(), value);
            }
        }

        match self.globals.borrow().get("main") {
            Some(Value::Function(f)) => self.call_function(&f, vec![], f.span),
            _ => Ok(Value::Unit),
        }
    }

    fn call_function(&mut self, func: &FunctionDecl, args: Vec<Value>, span: Span) -> RResult<Value> {
        if args.len() != func.params.len() {
            return Err(RuntimeError::new(
                format!(
                    "'{}' expects {} argument(s), got {}",
                    func.name,
                    func.params.len(),
                    args.len()
                ),
                span,
            ));
        }

        let scope = Environment::child(&self.globals);
        for (param, arg) in func.params.iter().zip(args) {
            scope.borrow_mut().define(param.name.clone(), arg);
        }

        match self.exec_block(&func.body, &scope)? {
            Flow::Return(v) => Ok(v),
            Flow::Normal => Ok(Value::Unit),
        }
    }

    fn call_builtin(&mut self, name: &str, args: Vec<Value>, span: Span) -> RResult<Value> {
        match name {
            "print" => {
                let text = args
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                writeln!(self.out, "{text}")
                    .map_err(|e| RuntimeError::new(format!("write failed: {e}"), span))?;
                Ok(Value::Unit)
            }
            other => Err(RuntimeError::new(format!("unknown builtin '{other}'"), span)),
        }
    }

    fn exec_block(&mut self, block: &Block, env: &Rc<RefCell<Environment>>) -> RResult<Flow> {
        let scope = Environment::child(env);
        for stmt in block {
            match self.exec_stmt(stmt, &scope)? {
                Flow::Normal => {}
                ret @ Flow::Return(_) => return Ok(ret),
            }
        }
        Ok(Flow::Normal)
    }

    fn exec_stmt(&mut self, stmt: &Stmt, env: &Rc<RefCell<Environment>>) -> RResult<Flow> {
        match stmt {
            Stmt::Let(decl) => {
                let value = self.eval_expr(&decl.value, env)?;
                env.borrow_mut().define(decl.name.clone(), value);
                Ok(Flow::Normal)
            }
            Stmt::Expr(expr) => {
                self.eval_expr(expr, env)?;
                Ok(Flow::Normal)
            }
            Stmt::Return(expr, span) => {
                let value = match expr {
                    Some(e) => self.eval_expr(e, env)?,
                    None => Value::Unit,
                };
                let _ = span;
                Ok(Flow::Return(value))
            }
            Stmt::If(if_stmt) => self.exec_if(if_stmt, env),
            Stmt::Block(b) => self.exec_block(b, env),
        }
    }

    fn exec_if(&mut self, if_stmt: &IfStmt, env: &Rc<RefCell<Environment>>) -> RResult<Flow> {
        let cond = self.eval_expr(&if_stmt.cond, env)?;
        let Value::Bool(cond) = cond else {
            return Err(RuntimeError::new(
                format!("if-condition must be a Bool, got {}", cond.type_name()),
                if_stmt.cond.span(),
            ));
        };

        if cond {
            self.exec_block(&if_stmt.then_block, env)
        } else {
            match &if_stmt.else_branch {
                Some(ElseBranch::Block(b)) => self.exec_block(b, env),
                Some(ElseBranch::If(nested)) => self.exec_if(nested, env),
                None => Ok(Flow::Normal),
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr, env: &Rc<RefCell<Environment>>) -> RResult<Value> {
        match expr {
            Expr::Number(n, _) => Ok(Value::Number(*n)),
            Expr::String(s, _) => Ok(Value::Str(s.clone())),
            Expr::Bool(b, _) => Ok(Value::Bool(*b)),
            Expr::Identifier(name, span) => env
                .borrow()
                .get(name)
                .ok_or_else(|| RuntimeError::new(format!("undefined variable '{name}'"), *span)),
            Expr::Unary { op, operand, span } => self.eval_unary(*op, operand, *span, env),
            Expr::Binary { op, left, right, span } => self.eval_binary(*op, left, right, *span, env),
            Expr::Call { callee, args, span } => self.eval_call(callee, args, *span, env),
        }
    }

    fn eval_unary(
        &mut self,
        op: UnaryOp,
        operand: &Expr,
        span: Span,
        env: &Rc<RefCell<Environment>>,
    ) -> RResult<Value> {
        let val = self.eval_expr(operand, env)?;
        match (op, &val) {
            (UnaryOp::Neg, Value::Number(n)) => Ok(Value::Number(-n)),
            (UnaryOp::Not, Value::Bool(b)) => Ok(Value::Bool(!b)),
            (UnaryOp::Neg, other) => Err(RuntimeError::new(
                format!("cannot negate a {}", other.type_name()),
                span,
            )),
            (UnaryOp::Not, other) => Err(RuntimeError::new(
                format!("cannot apply '!' to a {}", other.type_name()),
                span,
            )),
        }
    }

    fn eval_binary(
        &mut self,
        op: BinaryOp,
        left: &Expr,
        right: &Expr,
        span: Span,
        env: &Rc<RefCell<Environment>>,
    ) -> RResult<Value> {
        let l = self.eval_expr(left, env)?;
        let r = self.eval_expr(right, env)?;

        use BinaryOp::*;
        match op {
            Add => match (&l, &r) {
                (Value::Number(a), Value::Number(b)) => Ok(Value::Number(a + b)),
                (Value::Str(a), Value::Str(b)) => Ok(Value::Str(format!("{a}{b}"))),
                _ => Err(type_mismatch("+", &l, &r, span)),
            },
            Sub => numeric_op(&l, &r, span, "-", |a, b| Ok(a - b)),
            Mul => numeric_op(&l, &r, span, "*", |a, b| Ok(a * b)),
            Div => numeric_op(&l, &r, span, "/", |a, b| {
                if b == 0.0 {
                    Err(RuntimeError::new("division by zero", span))
                } else {
                    Ok(a / b)
                }
            }),
            Mod => numeric_op(&l, &r, span, "%", |a, b| {
                if b == 0.0 {
                    Err(RuntimeError::new("modulo by zero", span))
                } else {
                    Ok(a % b)
                }
            }),
            Eq => values_equal(&l, &r, span).map(Value::Bool),
            NotEq => values_equal(&l, &r, span).map(|eq| Value::Bool(!eq)),
            Lt => numeric_cmp(&l, &r, span, "<", |a, b| a < b),
            LtEq => numeric_cmp(&l, &r, span, "<=", |a, b| a <= b),
            Gt => numeric_cmp(&l, &r, span, ">", |a, b| a > b),
            GtEq => numeric_cmp(&l, &r, span, ">=", |a, b| a >= b),
        }
    }

    fn eval_call(
        &mut self,
        callee: &Expr,
        args: &[Expr],
        span: Span,
        env: &Rc<RefCell<Environment>>,
    ) -> RResult<Value> {
        let callee_val = self.eval_expr(callee, env)?;
        let mut arg_values = Vec::with_capacity(args.len());
        for arg in args {
            arg_values.push(self.eval_expr(arg, env)?);
        }

        match callee_val {
            Value::Function(f) => self.call_function(&f, arg_values, span),
            Value::Builtin(name) => self.call_builtin(name, arg_values, span),
            other => Err(RuntimeError::new(
                format!("'{}' is not callable", other.type_name()),
                span,
            )),
        }
    }
}

fn type_mismatch(op: &str, l: &Value, r: &Value, span: Span) -> RuntimeError {
    RuntimeError::new(
        format!(
            "cannot apply '{op}' to {} and {}",
            l.type_name(),
            r.type_name()
        ),
        span,
    )
}

fn numeric_op(
    l: &Value,
    r: &Value,
    span: Span,
    op: &str,
    f: impl FnOnce(f64, f64) -> RResult<f64>,
) -> RResult<Value> {
    match (l, r) {
        (Value::Number(a), Value::Number(b)) => f(*a, *b).map(Value::Number),
        _ => Err(type_mismatch(op, l, r, span)),
    }
}

fn numeric_cmp(
    l: &Value,
    r: &Value,
    span: Span,
    op: &str,
    f: impl FnOnce(f64, f64) -> bool,
) -> RResult<Value> {
    match (l, r) {
        (Value::Number(a), Value::Number(b)) => Ok(Value::Bool(f(*a, *b))),
        _ => Err(type_mismatch(op, l, r, span)),
    }
}

fn values_equal(l: &Value, r: &Value, span: Span) -> RResult<bool> {
    match (l, r) {
        (Value::Number(a), Value::Number(b)) => Ok(a == b),
        (Value::Str(a), Value::Str(b)) => Ok(a == b),
        (Value::Bool(a), Value::Bool(b)) => Ok(a == b),
        (Value::Unit, Value::Unit) => Ok(true),
        _ => Err(RuntimeError::new(
            format!("cannot compare {} and {}", l.type_name(), r.type_name()),
            span,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;
    use crate::parser::Parser;
    use std::io;

    /// A `Write` sink backed by an `Rc<RefCell<Vec<u8>>>` so tests can
    /// inspect what a program printed after the interpreter (which owns
    /// its output sink) has finished running.
    #[derive(Clone)]
    struct SharedBuf(Rc<RefCell<Vec<u8>>>);
    impl Write for SharedBuf {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.0.borrow_mut().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn run(src: &str) -> (RResult<Value>, String) {
        let (tokens, lex_errors) = Lexer::new(src).tokenize();
        assert!(lex_errors.is_empty(), "{lex_errors:?}");
        let (program, parse_errors) = Parser::new(tokens).parse_program();
        assert!(parse_errors.is_empty(), "{parse_errors:?}");

        let buf = Rc::new(RefCell::new(Vec::new()));
        let mut interp = Interpreter::new(Box::new(SharedBuf(buf.clone())));
        let result = interp.run(&program);
        let output = String::from_utf8(buf.borrow().clone()).unwrap();
        (result, output)
    }

    #[test]
    fn arithmetic_and_precedence() {
        let (result, _) = run("fn main() -> Int { return 1 + 2 * 3 }");
        assert!(matches!(result, Ok(Value::Number(n)) if n == 7.0));
    }

    #[test]
    fn recursive_fibonacci() {
        let src = r#"
            fn fib(n: Int) -> Int {
                if n < 2 { return n }
                return fib(n - 1) + fib(n - 2)
            }
            fn main() -> Int { return fib(10) }
        "#;
        let (result, _) = run(src);
        assert!(matches!(result, Ok(Value::Number(n)) if n == 55.0));
    }

    #[test]
    fn print_builtin_writes_output() {
        let src = r#"
            fn main() {
                print("hello")
                print(1 + 2)
            }
        "#;
        let (result, output) = run(src);
        assert!(result.is_ok(), "{result:?}");
        assert_eq!(output, "hello\n3\n");
    }

    #[test]
    fn integers_print_without_trailing_dot_zero() {
        let (_, output) = run("fn main() { print(4 / 2) }");
        assert_eq!(output, "2\n");
    }

    #[test]
    fn if_else_chooses_correct_branch() {
        let src = r#"
            fn classify(n: Int) -> Int {
                if n < 0 { return 0 }
                else if n == 0 { return 1 }
                else { return 2 }
            }
            fn main() -> Int { return classify(0) }
        "#;
        let (result, _) = run(src);
        assert!(matches!(result, Ok(Value::Number(n)) if n == 1.0));
    }

    #[test]
    fn string_concatenation() {
        let (_, output) = run(r#"fn main() { print("foo" + "bar") }"#);
        assert_eq!(output, "foobar\n");
    }

    #[test]
    fn unary_not_and_negation() {
        let src = r#"
            fn main() {
                print(!true)
                print(-5)
            }
        "#;
        let (_, output) = run(src);
        assert_eq!(output, "false\n-5\n");
    }

    #[test]
    fn division_by_zero_is_a_runtime_error_not_a_panic() {
        let (result, _) = run("fn main() -> Int { return 1 / 0 }");
        let err = result.unwrap_err();
        assert!(err.message.contains("division by zero"));
    }

    #[test]
    fn undefined_variable_is_reported() {
        let (result, _) = run("fn main() -> Int { return doesnotexist }");
        let err = result.unwrap_err();
        assert!(err.message.contains("undefined variable"));
    }

    #[test]
    fn type_mismatch_on_arithmetic_is_reported() {
        let (result, _) = run(r#"fn main() { let x = 1 + "two" }"#);
        let err = result.unwrap_err();
        assert!(err.message.contains("cannot apply"));
    }

    #[test]
    fn wrong_argument_count_is_reported() {
        let src = r#"
            fn add(a: Int, b: Int) -> Int { return a + b }
            fn main() -> Int { return add(1) }
        "#;
        let (result, _) = run(src);
        let err = result.unwrap_err();
        assert!(err.message.contains("expects 2 argument"));
    }

    #[test]
    fn functions_can_forward_reference_each_other() {
        // `main` calls `helper`, which is declared *after* it — this
        // must work because Pass 1 registers every function up front.
        let src = r#"
            fn main() -> Int { return helper() }
            fn helper() -> Int { return 42 }
        "#;
        let (result, _) = run(src);
        assert!(matches!(result, Ok(Value::Number(n)) if n == 42.0));
    }

    #[test]
    fn block_scoping_does_not_leak_out() {
        // `x` defined inside the if-block must not be visible after it.
        let src = r#"
            fn main() -> Int {
                if true {
                    let x = 1
                }
                return x
            }
        "#;
        let (result, _) = run(src);
        let err = result.unwrap_err();
        assert!(err.message.contains("undefined variable"));
    }

    #[test]
    fn no_main_function_runs_top_level_lets_and_returns_unit() {
        let (result, _) = run("let x = 1 + 1");
        assert!(matches!(result, Ok(Value::Unit)));
    }

    #[test]
    fn calling_a_non_function_is_reported_not_panicked() {
        let (result, _) = run(r#"fn main() { let x = 5 x() }"#);
        let err = result.unwrap_err();
        assert!(err.message.contains("is not callable"));
    }
}
