{
  description = "Ratchets development tools for CSF sandboxes";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/d3b13ad75cc492690728f9307e443dec9ef9a20e";
    rust-overlay = {
      url = "github:oxalica/rust-overlay/b444040d9bdb292abbd223922d24d57f7ee8b7cd";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ rust-overlay.overlays.default ];
      };
      rust = pkgs.rust-bin.stable."1.92.0".minimal.override {
        extensions = [ "rustfmt" "clippy" ];
      };
      rustPlatform = pkgs.makeRustPlatform { cargo = rust; rustc = rust; };
      beads = pkgs.stdenvNoCC.mkDerivation rec {
        pname = "beads-rust";
        version = "0.7.6";
        src = pkgs.fetchurl {
          url = "https://github.com/Dicklesworthstone/beads_rust/releases/download/v${version}/br-${version}-linux_musl_amd64.tar.gz";
          hash = "sha256-KLifjyZUCkyeYkKzyfyTvN2J9OwLnJeSiVAoxT9b8r0=";
        };
        dontUnpack = true;
        installPhase = ''
          runHook preInstall
          mkdir -p "$out/bin"
          tar -xOf "$src" br > "$out/bin/br"
          chmod 0755 "$out/bin/br"
          runHook postInstall
        '';
      };
      ratchets = rustPlatform.buildRustPackage rec {
        pname = "ratchets";
        version = "0.3.1";
        src = pkgs.fetchCrate {
          inherit pname version;
          hash = "sha256-EBYBBCK975vAf51L1qXIjkqsH55wkq7Dn+LfTFpOJVI=";
        };
        cargoHash = "sha256-5d8zTWsAQ+Oou8b7EGb3+yf7YAQA8Patt6UJgeNcmeg=";
        nativeCheckInputs = [ pkgs.gitMinimal ];
      };
    in
    {
      packages.${system}.default = pkgs.buildEnv {
        name = "ratchets-csf-runtime";
        paths = [ rust pkgs.cargo-nextest pkgs.pkg-config beads ratchets ];
        pathsToLink = [ "/bin" ];
        # The CSF Git shim delegates temporary test repositories to real-git.
        postBuild = ''
          ln -s "${pkgs.gitMinimal}/bin/git" "$out/bin/real-git"
        '';
      };
    };
}
