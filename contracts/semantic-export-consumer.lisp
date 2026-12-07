; CML consumer metadata for SENS `cml-export-1` (export contract 6.0).
; This is an auxiliary surface/role inventory, NOT Contract 12 semantic input.
; SENS remains the sole authority for language meaning and typed identity.

((kind . cml-surface-role-inventory-consumer)
 (version . (0 4))
 (status . consuming-slice-1-inventory-only)
 (producer . ((repository . juv4uk/sens)
              (task . CML-SEMANTIC-EXPORT-V1)
              (commit . a1438816cd3fa4490e592a69dcc2b9084f68d960)
              (binary . cml-export)
              (authority . sens-generated-export)))
 (consumer . ((repository . juv4uk/cml)
              (path . contracts/semantic-export-consumer.lisp)
              (module . src/semantic_export.rs)
              (vendored-artifact . contracts/mylisp-cml-export.lisp)
              (authority . cml-inventory-reader)))
 (scope
  . (export-schema-version
     producer-row-codewords
     surface-aliases
     role-label
     callable-flag
     producer-content-digest))
 (not-authoritative-for
  . (domain-identity
     source-admission
     admitted-law
     proof-or-authority-chain
     mechanism-admission
     backend-selection
     execution-semantics))
 (identity-boundary
  . "A row codeword is an opaque producer label here. Do not infer its domain from width, spelling, or bit content; Contract 12 identity requires exact bits + exact domain + admitted/proved law.")
 (typed-compiler-input
  . ((format . compiler-semantic-input/1)
     (consumer . src/sens_compiler_export.rs)
     (status . separate-current-authority-path)))
 (first-vertical-slice
  . ((program-shape . named-def-plus-recursion)
     (inventory-row-codewords . (001 101 110 0010 0011 01011))
     (forms . (quote eq cond lambda define subtraction))
     (evidence . tests/semantic_export_slice1_test.rs)
     (evidence-boundary . "Inventory parser/pin tests and compile_and_run C-path smoke tests are separate witnesses. The smoke test does not consume this parsed export.")
     (note . "The vendored contracts/mylisp-cml-export.lisp is byte-identical to sens-cml-export.contract at producer snapshot a1438816cd3fa4490e592a69dcc2b9084f68d960 (SENS Contract 12.0); the artifact is byte-identical to its 11.8 form — digest unchanged, verified at both revisions; contract 6.0; FNV-1a 64 digest c016086d58cbd33b. This is a surface/role projection, not a domain-qualified identity or admission proof.")))
 (non-goals
  . (Contract-12-semantic-admission
     DomainIdentity-decoding
     law-or-proof-verification
     mechanism-admission
     IR-or-backend-dispatch
     second-semantic-specification
     raising-global-compatibility-claim
     implementing-wsm-eval-string))
 (integration-plan
  . ((1 . "Vendor exact SENS inventory at contracts/mylisp-cml-export.lisp")
     (2 . "Parse schema, row codewords, surfaces, role labels, and hard-pinned digest")
     (3 . "Keep the projection out of source admission, IR lowering, and backend dispatch")
     (4 . "Use compiler-semantic-input/1 plus typed authority/proof checks for current Contract 12 compiler intake")))
 (resolved-by-cml
  . ((delivery . committed-artifact)
     (next-inventory-slice-owner . cml-by-real-need)))
 (current-cml-claim
  . ((global-contract . (2 0))
     (partial . (3.0-c-backend-errors 5.0-decimal-reader 6.0-canon-static-reject))
     (via . claim-authority.lisp))))
