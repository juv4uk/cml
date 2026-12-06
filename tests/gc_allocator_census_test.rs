const SOURCE: &str = include_str!("../src/x86_freestanding.rs");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Policy {
    ConditionalCertified,
    NotASafepoint,
    UnknownNeedsRootProof,
}

#[derive(Clone, Copy, Debug)]
struct AllocatorOwner {
    name: &'static str,
    direct_cons: usize,
    direct_closure_new: usize,
    direct_rational_new: usize,
    policy: Policy,
    note: &'static str,
}

const OWNERS: &[AllocatorOwner] = &[
    AllocatorOwner {
        name: "compile_program",
        direct_cons: 0,
        direct_closure_new: 1,
        direct_rational_new: 0,
        policy: Policy::NotASafepoint,
        note: "startup named-closure allocation; runtime currently OOMs on capacity exhaustion and must not collect here until global rewriteable roots are proved",
    },
    AllocatorOwner {
        name: "emit_rational_literal",
        direct_cons: 0,
        direct_closure_new: 0,
        direct_rational_new: 1,
        policy: Policy::NotASafepoint,
        note: "separate append-only Boxed arena with no GC/recycling; preserve deterministic OOM rather than treating this call as a cons-heap safepoint",
    },
    AllocatorOwner {
        name: "emit_runtime_call_with_structured_args",
        direct_cons: 0,
        direct_closure_new: 0,
        direct_rational_new: 0,
        policy: Policy::ConditionalCertified,
        note: "runtime-call-structured when bounded completeness is proved; otherwise not a safepoint",
    },
    AllocatorOwner {
        name: "emit_pack_rest_list",
        direct_cons: 1,
        direct_closure_new: 0,
        direct_rational_new: 0,
        policy: Policy::ConditionalCertified,
        note: "pack-rest-bounded when caller proves complete preserved roots; otherwise not a safepoint",
    },
    AllocatorOwner {
        name: "emit_fixed_arity_closure_value",
        direct_cons: 1,
        direct_closure_new: 1,
        direct_rational_new: 0,
        policy: Policy::ConditionalCertified,
        note: "closure-capture-cons + closure-new-bounded only when current-frame completeness is proved",
    },
    AllocatorOwner {
        name: "emit_quoted",
        direct_cons: 2,
        direct_closure_new: 0,
        direct_rational_new: 0,
        policy: Policy::ConditionalCertified,
        note: "quote-bounded only when exact outer structured roots and active quote tails are complete",
    },
    AllocatorOwner {
        name: "emit_primitive_list",
        direct_cons: 1,
        direct_closure_new: 0,
        direct_rational_new: 0,
        policy: Policy::ConditionalCertified,
        note: "list-bounded with exact pending argument slots + tail register when frame completeness is proved",
    },
];

fn count(haystack: &str, needle: &str) -> usize {
    haystack.match_indices(needle).count()
}

fn leading_spaces(line: &str) -> usize {
    line.as_bytes().iter().take_while(|&&b| b == b' ').count()
}

fn is_fn_header(trimmed: &str, name: &str) -> bool {
    let tails = [
        format!("fn {name}("),
        format!("pub fn {name}("),
        format!("pub(crate) fn {name}("),
    ];
    tails.iter().any(|prefix| trimmed.starts_with(prefix))
}

fn any_fn_header(trimmed: &str) -> bool {
    trimmed.starts_with("fn ")
        || trimmed.starts_with("pub fn ")
        || trimmed.starts_with("pub(crate) fn ")
}

fn owner_source<'a>(source: &'a str, name: &str) -> &'a str {
    let mut offset = 0usize;
    let mut start = None;
    let mut indent = 0usize;

    for line in source.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if start.is_none() && is_fn_header(trimmed, name) {
            start = Some(offset);
            indent = leading_spaces(line);
        } else if let Some(begin) = start {
            if leading_spaces(line) == indent && any_fn_header(trimmed) {
                return &source[begin..offset];
            }
        }
        offset += line.len();
    }

    let begin = start.unwrap_or_else(|| panic!("allocator owner function {name} not found"));
    &source[begin..]
}

#[test]
fn every_direct_allocator_emission_belongs_to_the_declared_owner_census() {
    let expected_cons: usize = OWNERS.iter().map(|owner| owner.direct_cons).sum();
    let expected_closure_new: usize = OWNERS.iter().map(|owner| owner.direct_closure_new).sum();
    let expected_rational_new: usize = OWNERS.iter().map(|owner| owner.direct_rational_new).sum();

    assert_eq!(
        count(SOURCE, "call wsm_cons"),
        expected_cons,
        "new or removed direct wsm_cons emission requires an explicit #419 census update"
    );
    assert_eq!(
        count(SOURCE, "call wsm_closure_new"),
        expected_closure_new,
        "new or removed direct wsm_closure_new emission requires an explicit #419 census update"
    );
    assert_eq!(
        count(SOURCE, "call wsm_rational_new"),
        expected_rational_new,
        "new or removed direct wsm_rational_new emission requires an explicit #419 census update"
    );

    for owner in OWNERS {
        let body = owner_source(SOURCE, owner.name);
        let helper_cons = if owner.name == "emit_quoted" {
            count(owner_source(SOURCE, "emit_quoted_with_gc"), "call wsm_cons")
        } else {
            0
        };
        assert_eq!(
            count(body, "call wsm_cons") + helper_cons,
            owner.direct_cons,
            "{} changed its direct wsm_cons ownership; update #419 deliberately",
            owner.name
        );
        assert_eq!(
            count(body, "call wsm_closure_new"),
            owner.direct_closure_new,
            "{} changed its direct wsm_closure_new ownership; update #419 deliberately",
            owner.name
        );
        assert_eq!(
            count(body, "call wsm_rational_new"),
            owner.direct_rational_new,
            "{} changed its direct wsm_rational_new ownership; update #419 deliberately",
            owner.name
        );
    }
}

#[test]
fn certified_owner_families_keep_their_fail_closed_certificate_guards() {
    let structured = owner_source(SOURCE, "emit_runtime_call_with_structured_args");
    assert!(structured.contains(r#"runtime == "wsm_cons""#));
    assert!(structured.contains("gc_structured_context_complete"));
    assert!(structured.contains(r#""runtime-call-structured""#));
    assert_eq!(
        count(structured, "call {runtime}"),
        1,
        "shared runtime helper should own one dynamic call emission"
    );

    let pack_rest = owner_source(SOURCE, "emit_pack_rest_list");
    assert!(pack_rest.contains("if let Some(preserved_slots)"));
    assert!(pack_rest.contains(r#""pack-rest-bounded""#));
    assert_eq!(count(pack_rest, "call wsm_cons"), 1);

    let closure = owner_source(SOURCE, "emit_fixed_arity_closure_value");
    assert!(closure.contains("certificate_frame_is_complete"));
    assert!(closure.contains(r#""closure-capture-cons""#));
    assert!(closure.contains(r#""closure-new-bounded""#));
    assert_eq!(count(closure, "call wsm_cons"), 1);
    assert_eq!(count(closure, "call wsm_closure_new"), 1);

    let list = owner_source(SOURCE, "emit_primitive_list");
    assert!(list.contains("certificate_outer_slots"));
    assert!(list.contains(r#""list-bounded""#));
    assert!(list.contains(r#""wsm_cons""#));
    assert!(list.contains("gc_return_label"));
    assert_eq!(count(list, "call wsm_cons"), 1);

    let quoted = owner_source(SOURCE, "emit_quoted");
    assert!(quoted.contains("certificate_complete"));
    assert!(quoted.contains("emit_quoted_with_gc"));
    assert_eq!(count(quoted, "call wsm_cons"), 0);

    let quoted_helper = owner_source(SOURCE, "emit_quoted_with_gc");
    assert!(quoted_helper.contains(r#""quote-bounded""#));
    assert!(quoted_helper.contains(r#""wsm_cons""#));
    assert!(quoted_helper.contains("quote_tail_slots"));
    assert!(quoted_helper.contains("gc_return_label"));
    assert_eq!(
        count(quoted_helper, "call wsm_cons"),
        2,
        "proper and dotted quote loops own the two direct cons sites"
    );
}

#[test]
fn startup_named_closure_allocation_is_explicitly_not_a_safepoint() {
    let startup = OWNERS
        .iter()
        .find(|owner| owner.name == "compile_program")
        .expect("compile_program must stay in the allocator census");
    assert_eq!(startup.policy, Policy::NotASafepoint);

    let body = owner_source(SOURCE, "compile_program");
    assert_eq!(count(body, "call wsm_closure_new"), 1);
    assert_eq!(count(body, "call wsm_cons"), 0);
    assert!(body.contains("wsm_os_target::NIL"));
    assert!(body.contains(".Lnamed_closure_word_"));

    assert!(
        !body.contains("emit_gc_root_certificate")
            && !body.contains(r#""runtime-call-structured""#)
            && !body.contains(r#""pack-rest-bounded""#),
        "startup is NOT-A-SAFEPOINT: adding a GC certificate requires solving #424 global rewriteable roots first"
    );
}

#[test]
fn boxed_rational_allocation_is_explicitly_not_a_safepoint() {
    let rational = OWNERS
        .iter()
        .find(|owner| owner.name == "emit_rational_literal")
        .expect("emit_rational_literal must stay in the allocator census");
    assert_eq!(rational.policy, Policy::NotASafepoint);
    assert_eq!(rational.direct_rational_new, 1);
    assert!(rational.note.contains("append-only Boxed arena"));
    assert!(rational.note.contains("no GC/recycling"));

    let body = owner_source(SOURCE, "emit_rational_literal");
    assert_eq!(count(body, "call wsm_rational_new"), 1);
    assert!(body.contains("checked_rational_denominator"));
    assert!(
        !body.contains("emit_gc_root_certificate")
            && !body.contains("GC_SAFEPOINT")
            && !body.contains("quote-bounded")
            && !body.contains("closure-new-bounded"),
        "Boxed Rational allocation is NOT-A-SAFEPOINT and must not enter the cons root-map protocol"
    );
}

#[test]
fn unknown_allocator_owners_are_not_silently_treated_as_certified() {
    for owner in OWNERS
        .iter()
        .filter(|owner| owner.policy == Policy::UnknownNeedsRootProof)
    {
        let body = owner_source(SOURCE, owner.name);
        assert!(
            !body.contains(r#""runtime-call-structured""#)
                && !body.contains(r#""pack-rest-bounded""#)
                && !body.contains(r#""quote-bounded""#),
            "{} is UNKNOWN in #419 and must not inherit another owner's certificate kind",
            owner.name
        );
    }
}

#[test]
fn census_is_small_explicit_and_reviewable() {
    assert_eq!(OWNERS.len(), 7, "allocator frontier changed; update #419");
    assert_eq!(
        OWNERS
            .iter()
            .filter(|owner| owner.policy == Policy::ConditionalCertified)
            .count(),
        5
    );
    assert_eq!(
        OWNERS
            .iter()
            .filter(|owner| owner.policy == Policy::NotASafepoint)
            .count(),
        2
    );
    assert_eq!(
        OWNERS
            .iter()
            .filter(|owner| owner.policy == Policy::UnknownNeedsRootProof)
            .count(),
        0
    );

    for owner in OWNERS {
        assert!(!owner.note.is_empty());
        eprintln!(
            "{}: {:?}; direct_cons={}; direct_closure_new={}; direct_rational_new={}; {}",
            owner.name,
            owner.policy,
            owner.direct_cons,
            owner.direct_closure_new,
            owner.direct_rational_new,
            owner.note
        );
    }
}
