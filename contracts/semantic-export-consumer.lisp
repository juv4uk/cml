; CML consumer expectations for my-lisp CML-SEMANTIC-EXPORT-V1
; Consumer-side only — does NOT invent language semantics.
; my-lisp remains the sole authority for program meaning.
;
; Owner directive 2026-09-10: compiler stays synchronized with Lisp;
; CML must not hand-duplicate or invent language rules.

((kind . cml-semantic-export-consumer)
 (version . (0 3))
 (status . consuming-slice-1)
 (producer . ((repository . juv4uk/sens)
              (task . MYLISP-CML-SEMANTIC-EXPORT-V1)
              (commit . 2986ad677b7f5f14378fce04630041c38be5ea48)
              (binary . cml-export)
              (authority . language-core)))
 (consumer . ((repository . juv4uk/cml)
              (path . contracts/semantic-export-consumer.my)
              (module . src/semantic_export.rs)
              (vendored-artifact . contracts/mylisp-cml-export.wsm)
              (authority . compiler-middle-end)))
 (required-fields
  . (contract-identity
     semantic-form-identities
     surface-aliases
     admission-status
     export-version
     content-digest))
 (first-vertical-slice
  . ((program-shape . named-def-plus-recursion)
     (form-ids . (001 101 110 0010 0011 01011))
     (forms . (quote eq cond lambda define subtraction))
     (evidence . (tests/semantic_export_slice1_test.rs))
     (note . "count-down through C path; digest HARD-pinned to c016086d58cbd33b, vendored byte-for-byte from the producer artifact sens-cml-export.contract (contract 6.0). Identities are the producer's own bit widths, not zero-padded 8-bit slots; each was matched to its predecessor by surface, never by guessing a bit mapping.")))
 (non-goals
  . (backend-policy
     second-specification
     raising-global-compatibility-claim
     implementing-wsm-eval-string))
 (integration-plan
  . ((1 . "Vendored contracts/mylisp-cml-export.wsm (committed artifact)")
     (2 . "parse_export + validate_slice1 fail-closed")
     (3 . "Map form roles onto existing Ir / special-forms — no new eval rules")
     (4 . "Digest hard-pinned at contract 6.0 — done in consumer version 0.3")))
 (resolved-by-cml
  . ((delivery . committed-artifact)
     (next-slice-owner . cml-by-real-need)))
 (current-cml-claim
  . ((global-contract . (2 0))
     (partial . (3.0-c-backend-errors 5.0-decimal-reader 6.0-canon-static-reject))
     (via . claim-authority.my))))
