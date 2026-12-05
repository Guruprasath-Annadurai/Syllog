//! Affine ownership, borrowing, and lexical region contracts.

use syllog_semantic::check_syl;

fn codes(source: &str) -> Vec<String> {
    check_syl("ownership.syl", source)
        .diagnostics
        .into_iter()
        .map(|diagnostic| diagnostic.code)
        .collect()
}

#[test]
fn rejects_use_after_move_and_double_move() {
    let diagnostics = codes(
        r#"
fn consume() {
    let value: String = "owned"
    let first: String = value
    let second: String = value
}
"#,
    );
    assert!(diagnostics.contains(&"SYL2602".into()), "{diagnostics:?}");
}

#[test]
fn rejects_mutable_aliases_and_moves_while_borrowed() {
    let aliases = codes(
        r#"
fn aliases() {
    let value: String = "owned"
    let exclusive = &mut value
    let overlapping = &value
    exclusive
}
"#,
    );
    assert!(aliases.contains(&"SYL2603".into()), "{aliases:?}");

    let moved = codes(
        r#"
fn moved() {
    let value: String = "owned"
    let shared = &value
    let consumed: String = value
    shared
}
"#,
    );
    assert!(moved.contains(&"SYL2605".into()), "{moved:?}");
}

#[test]
fn rejects_local_borrow_escape_and_ambiguous_public_regions() {
    let local = codes(
        r#"
fn escape() -> &String {
    let value: String = "owned"
    return &value
}
"#,
    );
    assert!(local.contains(&"SYL2604".into()), "{local:?}");

    let ambiguous = codes("pub fn choose(left: &String, right: &String) -> &String { left }");
    assert!(ambiguous.contains(&"SYL2604".into()), "{ambiguous:?}");
}

#[test]
fn branch_join_marks_values_moved_on_any_path() {
    let diagnostics = codes(
        r#"
fn branch(flag: Bool) {
    let value: String = "owned"
    let selected: String = match flag {
        true => value,
        false => "fallback",
    }
    let invalid: String = value
}
"#,
    );
    assert!(diagnostics.contains(&"SYL2602".into()), "{diagnostics:?}");
}

#[test]
fn accepts_shared_aliases_and_non_lexical_reborrows() {
    let shared = codes(
        r#"
fn shared() {
    let value: String = "owned"
    let left = &value
    let right = &value
    left
    right
    return
}
"#,
    );
    assert!(
        !shared.iter().any(|code| code.starts_with("SYL26")),
        "{shared:?}"
    );

    let reborrow = codes(
        r#"
fn reborrow() {
    let value: String = "owned"
    let exclusive = &mut value
    exclusive
    let shared = &value
    shared
    return
}
"#,
    );
    assert!(
        !reborrow.iter().any(|code| code.starts_with("SYL26")),
        "{reborrow:?}"
    );
}

#[test]
fn named_output_regions_must_match_an_input_region() {
    let valid = codes("pub fn identity(value: &'a String) -> &'a String { value }");
    assert!(
        !valid.iter().any(|code| code.starts_with("SYL26")),
        "{valid:?}"
    );

    let invalid = codes("pub fn identity(value: &'a String) -> &'b String { value }");
    assert!(invalid.contains(&"SYL2604".into()), "{invalid:?}");
}

#[test]
fn rejects_borrows_that_cross_await_suspension() {
    let diagnostics = codes(
        r"
        fn ready(value: &String) -> &String { value }
async fn unsafe_suspend(value: String) -> &String {
            let borrowed = &value
            await ready(borrowed)
        }
        ",
    );
    assert!(
        diagnostics.iter().any(|code| code == "SYL2606"),
        "{diagnostics:?}"
    );
}

#[test]
fn lexical_shadowing_restores_the_outer_ownership_state() {
    let diagnostics = codes(
        r#"
        fn shadow(value: String) {
            {
                let value: String = "inner"
                let consumed: String = value
            }
            let first: String = value
            let second: String = value
        }
        "#,
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|code| code.as_str() == "SYL2602")
            .count(),
        1,
        "{diagnostics:?}"
    );
}

#[test]
fn user_algebraic_values_are_affine_without_an_explicit_copy_trait() {
    let diagnostics = codes(
        r"
        struct Record { enabled: Bool }
        fn consume(value: Record) {
            let first: Record = value
            let second: Record = value
        }
        ",
    );
    assert!(
        diagnostics.iter().any(|code| code == "SYL2602"),
        "{diagnostics:?}"
    );
}

#[test]
fn inferred_bindings_preserve_affine_ownership() {
    let diagnostics = codes(
        r"
        fn inferred(value: String) {
            let moved = value
            let first = moved
            let second = moved
        }
        ",
    );
    assert!(
        diagnostics.iter().any(|code| code == "SYL2602"),
        "{diagnostics:?}"
    );
}

#[test]
fn moves_of_disjoint_struct_fields_are_independent() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn consume(value: String) {}
        fn split(pair: Pair) {
            consume(pair.left)
            consume(pair.right)
        }
        ",
    );
    assert!(
        !diagnostics.iter().any(|code| code.starts_with("SYL26")),
        "{diagnostics:?}"
    );
}

#[test]
fn rejects_reusing_a_moved_field_and_moving_a_partial_aggregate() {
    let repeated = codes(
        r"
        struct Pair { left: String right: String }
        fn consume(value: String) {}
        fn invalid(pair: Pair) {
            consume(pair.left)
            consume(pair.left)
        }
        ",
    );
    assert!(repeated.contains(&"SYL2602".into()), "{repeated:?}");

    let aggregate = codes(
        r"
        struct Pair { left: String right: String }
        fn consume_text(value: String) {}
        fn consume_pair(value: Pair) {}
        fn invalid(pair: Pair) {
            consume_text(pair.left)
            consume_pair(pair)
        }
        ",
    );
    assert!(aggregate.contains(&"SYL2602".into()), "{aggregate:?}");
}

#[test]
fn permits_disjoint_field_loans_and_rejects_overlapping_loans() {
    let disjoint = codes(
        r"
        struct Pair { left: String right: String }
        fn inspect(left: &mut String, right: &mut String) {}
        fn valid(pair: Pair) {
            let left = &mut pair.left
            let right = &mut pair.right
            inspect(left, right)
        }
        ",
    );
    assert!(
        !disjoint.iter().any(|code| code.starts_with("SYL26")),
        "{disjoint:?}"
    );

    let overlapping = codes(
        r"
        struct Pair { left: String right: String }
        fn inspect(root: &mut Pair, field: &String) {}
        fn invalid(pair: Pair) {
            let root = &mut pair
            let field = &pair.left
            inspect(root, field)
        }
        ",
    );
    assert!(overlapping.contains(&"SYL2603".into()), "{overlapping:?}");
}

#[test]
fn a_field_cannot_move_while_its_overlapping_loan_is_live() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn keep(reference: &String, value: String) {}
        fn invalid(pair: Pair) {
            let borrowed = &pair.left
            keep(borrowed, pair.left)
        }
        ",
    );
    assert!(diagnostics.contains(&"SYL2605".into()), "{diagnostics:?}");
}

#[test]
fn inferred_field_bindings_keep_the_projected_affinity() {
    let diagnostics = codes(
        r"
        struct Pair { text: String enabled: Bool }
        fn invalid(pair: Pair) {
            let text = pair.text
            let first = text
            let second = text
            let enabled_once = pair.enabled
            let enabled_twice = pair.enabled
        }
        ",
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|code| code.as_str() == "SYL2602")
            .count(),
        1,
        "{diagnostics:?}"
    );
}

#[test]
fn branch_join_unions_partial_move_paths() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn consume(value: String) -> U64 { 0 }
        fn invalid(pair: Pair, flag: Bool) {
            let selected = match flag {
                true => consume(pair.left),
                false => 0,
            }
            consume(pair.left)
            consume(pair.right)
        }
        ",
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|code| code.as_str() == "SYL2602")
            .count(),
        1,
        "{diagnostics:?}"
    );
}

#[test]
fn match_payload_bindings_are_affine_with_arm_local_scope() {
    let diagnostics = codes(
        r"
        fn consume(value: String) -> U64 { 0 }
        fn invalid(value: Option<String>, outer: String) -> U64 {
            let selected = match value {
                Option::some(payload) => {
                    consume(payload)
                    consume(payload)
                },
                Option::none => 0,
            }
            let first = outer
            let second = outer
            selected
        }
        ",
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|code| code.as_str() == "SYL2602")
            .count(),
        2,
        "{diagnostics:?}"
    );
}

#[test]
fn pattern_binding_shadowing_does_not_move_the_outer_binding() {
    let diagnostics = codes(
        r"
        fn consume(value: String) -> U64 { 0 }
        fn valid(value: Option<String>, payload: String) -> U64 {
            let selected = match value {
                Option::some(payload) => consume(payload),
                Option::none => 0,
            }
            consume(payload)
        }
        ",
    );
    assert!(
        !diagnostics.iter().any(|code| code.starts_with("SYL26")),
        "{diagnostics:?}"
    );
}

#[test]
fn nested_user_enum_payload_bindings_preserve_affinity() {
    let diagnostics = codes(
        r"
        enum Envelope { data(Option<String>) empty }
        fn consume(value: String) -> U64 { 0 }
        fn invalid(value: Envelope) -> U64 {
            match value {
                Envelope::data(Option::some(payload)) => {
                    consume(payload)
                    consume(payload)
                },
                Envelope::data(Option::none) => 0,
                Envelope::empty => 0,
            }
        }
        ",
    );
    assert_eq!(
        diagnostics
            .iter()
            .filter(|code| code.as_str() == "SYL2602")
            .count(),
        1,
        "{diagnostics:?}"
    );
}

#[test]
fn direct_field_borrows_cannot_hide_inside_awaited_expressions() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn ready(value: &String) -> U64 { 0 }
        async fn invalid(pair: Pair) -> U64 {
            await ready(&pair.left)
        }
        ",
    );
    assert!(diagnostics.contains(&"SYL2606".into()), "{diagnostics:?}");
}

#[test]
fn field_loan_ending_before_await_does_not_poison_the_suspension() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn inspect(value: &String) -> U64 { 0 }
        fn ready(value: String) -> String { value }
        async fn valid(pair: Pair) -> String {
            let borrowed = &pair.left
            inspect(borrowed)
            await ready(pair.right)
        }
        ",
    );
    assert!(
        !diagnostics.iter().any(|code| code == "SYL2606"),
        "{diagnostics:?}"
    );
}

#[test]
fn shadowed_reference_bindings_keep_their_outer_loan_live() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn inspect(value: &String) -> U64 { 0 }
        fn consume(value: String) -> U64 { 0 }
        fn invalid(pair: Pair, value: Option<String>) -> U64 {
            let borrowed = &pair.left
            let selected = match value {
                Option::some(borrowed) => consume(pair.left),
                Option::none => 0,
            }
            inspect(borrowed)
        }
        ",
    );
    assert!(diagnostics.contains(&"SYL2605".into()), "{diagnostics:?}");
}

#[test]
fn nested_field_moves_preserve_sibling_branches_and_reject_ancestors() {
    let ok = codes(
        r"
        struct Leaf { a: String b: String }
        struct Outer { left: Leaf right: String }
        fn take(value: String) -> U64 { 0 }
        fn valid(outer: Outer) -> U64 {
            let x = take(outer.left.a)
            let y = take(outer.left.b)
            take(outer.right)
        }
        ",
    );
    assert!(ok.is_empty(), "{ok:?}");

    let bad = codes(
        r"
        struct Leaf { a: String b: String }
        struct Outer { left: Leaf right: String }
        fn take(value: String) -> U64 { 0 }
        fn take_leaf(value: Leaf) -> U64 { 0 }
        fn invalid(outer: Outer) -> U64 {
            let x = take(outer.left.a)
            take_leaf(outer.left)
        }
        ",
    );
    assert!(bad.contains(&"SYL2602".into()), "{bad:?}");
}

#[test]
fn function_argument_move_prevents_subsequent_field_and_borrow_use() {
    let diagnostics = codes(
        r"
        struct Pair { left: String right: String }
        fn consume_pair(pair: Pair) -> U64 { 0 }
        fn inspect(value: &String) -> U64 { 0 }
        fn invalid(pair: Pair) -> U64 {
            let dropped = consume_pair(pair)
            inspect(&pair.right)
        }
        ",
    );
    assert!(diagnostics.contains(&"SYL2602".into()), "{diagnostics:?}");
}

#[test]
fn scope_exit_ends_block_local_borrow_before_outer_move() {
    let diagnostics = codes(
        r"
        fn inspect(value: &String) -> U64 { 0 }
        fn consume(value: String) -> U64 { 0 }
        fn valid(text: String) -> U64 {
            let ignored = {
                let r = &text
                inspect(r)
            }
            consume(text)
        }
        ",
    );
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}
