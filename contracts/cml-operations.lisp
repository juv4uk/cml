; cml-operations.lisp — machine-readable table of CML operations and Canon projections
; Generated with the pinned SENS Contract 12 exact-identity API. DO NOT EDIT BY HAND.

((kind . cml-operations-table)
 (version . (1 0))
 (authority . ((language . juv4uk/sens)
               (compiler . juv4uk/cml)))
 (operations
  . ())
 (current-x86-mechanisms
  . (((mechanism . atom-predicate-d1) (cml-ir . "PrimOp::CompilerMechanism(AtomPredicateD1)") (runtime-import . wsm_atom_predicate_bit) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs))
    ((mechanism . atom-equality-d1) (cml-ir . "PrimOp::CompilerMechanism(AtomEqualityD1)") (runtime-import . wsm_eq_predicate_bit) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs))
    ((mechanism . pair-construct) (cml-ir . "PrimOp::CompilerMechanism(PairConstruct)") (runtime-import . wsm_cons) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs))
    ((mechanism . pair-head) (cml-ir . "PrimOp::CompilerMechanism(SelectorHead)") (runtime-import . wsm_car) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs))
    ((mechanism . pair-tail) (cml-ir . "PrimOp::CompilerMechanism(SelectorTail)") (runtime-import . wsm_cdr) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs))
    ((mechanism . conditional-exact-d1) (cml-ir . "PrimOp::CompilerConditionalExactD1(ConditionalD1)") (runtime-import . wsm_predicate_bit_bits) (target-abi-version . 11) (status . evidence-backed) (witness . tests/wsm_os_current_x86_bridge_test.rs)))))
