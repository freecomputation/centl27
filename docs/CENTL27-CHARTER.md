# CENTL27 engineering charter

Status: development; no qualified CENTL27 release yet.

## Gate 0 — preserve and establish baseline
- Retain upstream Git history and research artifacts; never rewrite the CENTL26 archive.
- Record source commit, dependency licenses, toolchain and existing tests.
- Run inherited Rust and OCaml test suites; record failures rather than hide them.
- Audit every distributed component before shipping under AGPL-3.0-only.

## Gate 1 — correctness and contracts
- Exact integer/rational canonicalization; separately represent symbolic, enclosed approximate, unknown and failed results.
- Transactional notebook cells: failed statements must not modify session state.
- Differential and property-based tests for arithmetic, algebra and calculus; bound expensive operations.
- Verify scientific units, constants, assumptions and provenance.
- Preserve Erdős–Straus certificates and distinguish finite search from proof.

## Gate 2 — portable computational kernel
- Inventory filesystem, network, clock, native backend and process dependencies.
- Separate pure computation from desktop/server adapters.
- Qualify wasm32 builds; use a browser worker, bounded requests and explicit cancellation.
- Reuse the same kernel contract for browser and native editions, not a separate approximation engine.

## Gate 3 — workbench
- Accessible responsive notebooks, plots, typed results, reproducible exports and local persistence.
- Native Windows, macOS and Linux packaging, plus downloadable offline web assets.
- Publish documentation, compatibility matrices and signed checksums.

## Release gate
No 27.x release until regression, license, numerical, packaging and browser compatibility checks pass. The Foundation website is https://freecomputation.org/centl27/. Browser arithmetic preview is independent of the inherited kernel.

Upstream snapshot: 6cb70242a392e8589779323e6df76f9f0e3c06a0 (nightwarelabz/centl).
