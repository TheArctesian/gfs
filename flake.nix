{
  description = "RustFS - A graph-based file system implementation in Rust";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" ];
        };
        
        # FUSE libraries for NixOS
        fuseLibs = with pkgs; [
          fuse3
          pkg-config
        ];
        
        # Development dependencies
        devDeps = with pkgs; [
          rustToolchain
          cargo-edit
          cargo-watch
          cargo-deny
          cargo-audit
          rustfmt
          clippy
          
          # Documentation
          mdbook
          
          # Testing
          valgrind
          
          # System libraries
          openssl
          libffi
        ];
        
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = devDeps ++ fuseLibs;
          
          shellHook = ''
            echo "RustFS Development Environment"
            echo "=============================="
            echo "Rust toolchain: $(rustc --version)"
            echo "FUSE3 version: $(pkg-config --modversion fuse3)"
            echo ""
            echo "Available commands:"
            echo "  cargo build         - Build the project"
            echo "  cargo test          - Run tests"
            echo "  cargo run format    - Format a filesystem"
            echo "  cargo run mount     - Mount a filesystem"
            echo "  cargo run snapshot  - Create a snapshot"
            echo ""
            echo "For FUSE to work properly, ensure you have the following:"
            echo "  sudo modprobe fuse"
            echo "  sudo usermod -a -G fuse $USER"
            echo ""
          '';
          
          # Set environment variables for FUSE
          FUSE_LIBRARY_PATH = "${pkgs.fuse3}/lib";
          PKG_CONFIG_PATH = "${pkgs.fuse3}/lib/pkgconfig:${pkgs.pkg-config}/lib/pkgconfig";
        };

        packages.default = pkgs.rustPlatform.buildRustPackage {
          pname = "rustfs";
          version = "0.1.0";
          
          src = ./.;
          
          cargoLock = {
            lockFile = ./Cargo.lock;
          };
          
          nativeBuildInputs = with pkgs; [
            pkg-config
            rustToolchain
          ];
          
          buildInputs = fuseLibs ++ (with pkgs; [
            openssl
          ]);
          
          # Tests might require special permissions for FUSE
          doCheck = false;
          
          meta = with pkgs.lib; {
            description = "A graph-based file system implementation in Rust";
            homepage = "https://github.com/your-username/rustfs";
            license = licenses.mit;
            maintainers = [ maintainers.your-name ];
            platforms = platforms.linux;
          };
        };
        
        # NixOS module for the filesystem
        nixosModules.rustfs = { config, lib, pkgs, ... }:
          with lib;
          let
            cfg = config.services.rustfs;
          in {
            options.services.rustfs = {
              enable = mkEnableOption "RustFS graph-based filesystem";
              
              devices = mkOption {
                type = types.attrsOf (types.submodule {
                  options = {
                    device = mkOption {
                      type = types.path;
                      description = "Path to the device or file";
                    };
                    
                    mountPoint = mkOption {
                      type = types.path;
                      description = "Where to mount the filesystem";
                    };
                    
                    options = mkOption {
                      type = types.listOf types.str;
                      default = [ "rw" ];
                      description = "Mount options";
                    };
                  };
                });
                default = {};
                description = "RustFS filesystems to mount";
              };
            };
            
            config = mkIf cfg.enable {
              # Ensure FUSE is available
              boot.kernelModules = [ "fuse" ];
              
              # Add rustfs package
              environment.systemPackages = [ self.packages.${system}.default ];
              
              # Create systemd services for each filesystem
              systemd.services = mapAttrs' (name: fs: nameValuePair "rustfs-${name}" {
                description = "RustFS filesystem ${name}";
                wantedBy = [ "multi-user.target" ];
                after = [ "local-fs.target" ];
                
                serviceConfig = {
                  Type = "forking";
                  ExecStart = "${self.packages.${system}.default}/bin/rustfs mount ${fs.device} ${fs.mountPoint}";
                  ExecStop = "${pkgs.fuse}/bin/fusermount -u ${fs.mountPoint}";
                  Restart = "on-failure";
                  User = "root";
                };
                
                preStart = ''
                  mkdir -p ${fs.mountPoint}
                '';
              }) cfg.devices;
            };
          };
      });
}