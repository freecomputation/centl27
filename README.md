# CENTL27

**Free for science. Good maths should be free.**

CENTL27 is the in-development next generation of CENTL26: an exact-first mathematical, physical, chemical and scientific computing environment, developed by the Free Computation Foundation.

- [Official home](https://freecomputation.org/)
- [Engineering charter](docs/CENTL27-CHARTER.md)
- [Licensing](LICENSING.md): new software AGPL-3.0-only; inherited Apache-2.0 notices preserved.
- [CENTL26 documentation and build instructions](docs/CENTL26-README.md)
- [Original upstream](https://github.com/nightwarelabz/centl)

**Development baseline:** this fork preserves the original code, research, and build configuration. Existing binaries and version strings still identify CENTL26. No CENTL27 release or browser WebAssembly build has been qualified yet.

The first engineering change stages multi-statement notebook execution so that failures do not publish partial session state. Regression tests are included; run `cargo test --locked --test centl27_transactions` and the inherited test suites before release.

