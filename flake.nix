{
    inputs = {
        nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
        rust-overlay = {
            url = "github:oxalica/rust-overlay";
            inputs.nixpkgs.follows = "nixpkgs";
        };
        flake-utils.url = "github:numtide/flake-utils";
    };
    outputs = {
        self,
        nixpkgs,
        rust-overlay,
        flake-utils,
        ...
    }: let
        inherit (nixpkgs) lib;
        cargoToml = lib.importTOML ./Cargo.toml;
    in
        flake-utils.lib.eachDefaultSystem (system: let
            pkgs = import nixpkgs {
                inherit system;
                overlays = [(import rust-overlay)];
            };
        in {
            packages = {
                pseudo = let
                    rust = pkgs.rust-bin.selectLatestNightlyWith (toolchain: toolchain.default);
                    rustPlatform = pkgs.makeRustPlatform {
                        cargo = rust;
                        rustc = rust;
                    };
                in
                    rustPlatform.buildRustPackage.override {
                        stdenv = pkgs.stdenvAdapters.useMoldLinker pkgs.clangStdenv;
                    } rec {
                        pname = "pseudo";
                        src = pkgs.nix-gitignore.gitignoreSource [] ./.;
                        inherit (cargoToml.package) version;
                        cargoLock.lockFile = ./Cargo.lock;
                    };
                default = self.packages.${system}.pseudo;
            };
            formatter = pkgs.alejandra;
            devShells = {
                default = pkgs.mkShell {
                    inputsFrom = [self.packages.${system}.pseudo];
                    packages = with pkgs; [
                        (rust-bin.selectLatestNightlyWith (toolchain:
                            toolchain.default.override {
                                extensions = [
                                    "rust-analyzer"
                                    "rust-src"
                                ];
                            }))
                    ];
                };
            };
            overlays.default = {
                inherit (self.packages.${system}) gang-garrison-rs;
            };
        });
}
