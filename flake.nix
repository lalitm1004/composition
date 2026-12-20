{
  description = "composition: a high-performance, opinion-free lines-of-code analysis tool";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    rust-overlay.inputs.nixpkgs.follows = "nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs { inherit system overlays; };

        # The single Rust toolchain for the project. `stable` tracks the latest
        # release; pin to a concrete version for full reproducibility.
        rust = pkgs.rust-bin.stable.latest.default.override {
          extensions = [
            "rust-src" # rust-analyzer needs the standard library sources
            "rust-analyzer"
            "clippy"
            "rustfmt"
          ];
        };
      in
      {
        formatter = pkgs.nixpkgs-fmt;

        devShells.default = pkgs.mkShell {
          name = "composition";

          buildInputs = [
            rust
            # Test runner: faster, richer output than `cargo test`.
            pkgs.cargo-nextest
            # Auto-run on file changes during development.
            pkgs.cargo-watch
            # Coverage instrumentation (mirrors the CI coverage job).
            pkgs.cargo-llvm-cov
            # Mutation testing (mirrors the weekly mutants workflow).
            pkgs.cargo-mutants
            # Supply-chain, license, and vulnerability checking (see deny.toml).
            pkgs.cargo-deny
            # Release automation: build binaries and generate the release workflow.
            pkgs.cargo-dist
          ];

          # rust-analyzer resolves the standard library source via this path.
          RUST_SRC_PATH = "${rust}/lib/rustlib/src/rust/library";

          shellHook = ''
            echo "composition dev shell: rustc $(rustc --version | cut -d' ' -f2)"
          '';
        };
      });
}
