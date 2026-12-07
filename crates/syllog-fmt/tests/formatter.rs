//! Formatter golden, comment, Unicode, and idempotence tests.

use syllog_fmt::{FormatError, format_source};

#[test]
fn formats_module_enum_match_and_preserves_comments() {
    let raw = r"
// Header comment
module   demo ;
use  math::add ;

/* block comment */
pub  enum   Mode{fast,safe,strict}
fn  score( m:Mode , x:I64 )->I64{
    let base:I64=match m{Mode::fast=>10,Mode::safe=>20,Mode::strict=>30,}; // arm comment
    return base+x;
}
";
    let once = format_source(raw).expect("valid source must format");
    let twice = format_source(&once).expect("formatted output must re-parse and format");
    assert_eq!(once, twice, "formatter must be idempotent");
    assert!(once.contains("// Header comment"));
    assert!(once.contains("/* block comment */"));
    assert!(once.contains("// arm comment"));
    assert!(once.contains("module demo;"));
    assert!(once.contains("use math::add;"));
    assert!(once.contains("fn score(m: Mode, x: I64) -> I64 {"));
}

#[test]
fn preserves_unicode_strings_and_comments_and_rejects_invalid_syntax() {
    let unicode = "// Unicode comment: αβγ 🚀\nfn main() -> I64 { let x: I64 = 42; x }\n";
    let once = format_source(unicode).unwrap();
    let twice = format_source(&once).unwrap();
    assert_eq!(once, twice);
    assert!(once.contains("αβγ 🚀"));

    let invalid = "fn broken( { -> }";
    assert!(matches!(
        format_source(invalid),
        Err(FormatError::InvalidSyntax(_))
    ));
}

#[test]
fn idempotent_across_executable_examples() {
    let ex = include_str!("../../../examples/executable_basics.syl");
    let once = format_source(ex).unwrap();
    let twice = format_source(&once).unwrap();
    assert_eq!(once, twice);
}

#[test]
fn golden_grammar_and_string_literal_preservation() {
    let src = "fn  greet ( )->String{\n    \"hello   world // not a comment /* keep */\"\n}\n";
    let once = format_source(src).unwrap();
    let twice = format_source(&once).unwrap();
    assert_eq!(once, twice);
    assert!(once.contains("\"hello   world // not a comment /* keep */\""));
}

#[test]
fn deterministic_generated_corpus_idempotence() {
    for idx in 0..24_usize {
        let op = match idx % 4 {
            0 => "+",
            1 => "-",
            2 => "*",
            _ => "/",
        };
        let ws = " ".repeat((idx % 3) + 1);
        let generated = format!(
            "module{ws}gen_{idx};\npub{ws}enum{ws}Flag_{idx}{{off,on}}\npub{ws}fn{ws}calc_{idx}(a:I64,b:I64)->I64{{\nlet{ws}v:I64=a{ws}{op}{ws}(b+1);\nmatch{ws}v<10{{true=>v,false=>10}}\n}}\n#[test]\nfn{ws}t_{idx}()->Bool{{calc_{idx}(2,3)==calc_{idx}(2,3)}}\n"
        );
        let first = format_source(&generated).expect("generated program must format");
        let second = format_source(&first).expect("formatted output must be idempotent");
        let again = format_source(&generated).expect("formatter must be deterministic");
        assert_eq!(first, second, "idempotence failed on case {idx}");
        assert_eq!(first, again, "determinism failed on case {idx}");
    }
}
