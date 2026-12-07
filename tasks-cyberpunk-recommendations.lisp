; CML-local recommendations derived from CROSS-REPO-TASK-RECOMMENDATIONS-2026-09-10.
; Parallel to compiler-tasks.my.

((kind . cml-cyberpunk-recommendations)
 (version . 2)
 (tasks .
  (("CP-DISPATCH-CORPUS" .
    ((priority . 9.0)
     (done . partial)
     (evidence . (tests/cyberpunk_dispatch_test.rs tests/conformance_matrix_test.rs))
     (commit . 10acff86)
     (capabilities . (compiler testing cyberpunk))
     (description . "Ukrainian/English host-dispatch fixtures through compiled-C path.")
     (acceptance . "teleport/give-weapon style programs compile; unknown event named; no silent skip.")
     (note . "Executable tests landed; full my-lisp fixture file automation still optional.")))
   ("CP-STRINGS-C-PATH" .
    ((priority . 8.8)
     (done . partial)
     (evidence . (tests/string_values_test.rs src/c_backend.rs))
     (description . "TAG_STRING on C path (CI applicator). Align with TAG_BOXED when contract ratifies.")))
   ("CP-EXPORT-HARD-PIN" .
    ((priority . 8.5)
     (done . t)
     (evidence . (src/semantic_export.rs tests/semantic_export_slice1_test.rs contracts/mylisp-cml-export.lisp))
     (description . "Hard-pin the vendored SENS export digest. Done: contracts/mylisp-cml-export.lisp is the producer's sens-cml-export.contract byte-for-byte (digest c016086d58cbd33b), tests/semantic_export_slice1_test.rs pins that digest as a separate constant, and src/semantic_export.rs recomputes FNV-1a 64 over the (forms ...) block so an edited body under a stale header fails closed. The older note named mylisp-cml-export.wsm, a file that never existed in either repository.")))
   ("CP-NO-WSM-EVAL-STRING" .
    ((priority . 9.5)
     (done . nil)
     (description . "Standing non-goal: never implement runtime reader/eval_string in cml backends."))))))
