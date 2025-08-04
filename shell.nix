# For users not using flakes
let
  nixpkgs = import <nixpkgs> {};
  rustOverlay = import (builtins.fetchTarball "https://github.com/oxalica/rust-overlay/archive/master.tar.gz");
  pkgs = import <nixpkgs> { overlays = [ rustOverlay ]; };
in
pkgs.mkShell {
  buildInputs = with pkgs; [
    # Rust toolchain
    rust-bin.stable.latest.default
    
    # FUSE libraries
    fuse3
    pkg-config
    
    # Development tools
    cargo-edit
    cargo-watch
    rustfmt
    clippy
    
    # System dependencies
    openssl
    libffi
  ];
  
  shellHook = ''
    echo "RustFS Development Environment (Traditional Nix)"
    echo "==============================================="
    echo "To use flakes instead, run: nix develop"
  '';
}