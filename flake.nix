{
  description = "Makepad Kit development shell for Apple Silicon macOS and x86-64 Linux";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      forSystems = nixpkgs.lib.genAttrs [
        "aarch64-darwin"
        "x86_64-linux"
      ];
      environments = forSystems (
        system:
        let
          pkgs = import nixpkgs {
            inherit system;
            overlays = [ rust-overlay.overlays.default ];
          };
          linux = pkgs.stdenv.hostPlatform.isLinux;
          # flake.lock fixes the stable release from the Rust overlay.
          toolchain = pkgs.rust-bin.stable.latest.minimal.override {
            extensions = [
              "rust-src"
              "rust-analyzer"
              "clippy"
              "rustfmt"
            ];
            targets = [ ];
          };
          tools = [
            toolchain
            pkgs.cargo-nextest
            (pkgs.python3.withPackages (py: [ py.pillow ]))
          ] ++ pkgs.lib.optionals linux [
            pkgs.pkg-config
            pkgs.clang
          ];
          # Makepad's native window, drawing, video and audio backends.
          libraries = pkgs.lib.optionals linux (with pkgs; [
            openssl
            libx11
            libxcursor
            libxkbcommon
            libxrandr
            libxi
            libxinerama
            alsa-lib
            libpulseaudio
            wayland
            wayland-protocols
            libGL
            libdrm
            libgbm
            vulkan-loader
            gst_all_1.gstreamer
            gst_all_1.gst-plugins-base
          ]);
          versions = ''
            rustc --version
            cargo --version
            python3 --version
          '';
        in
        {
          shell = pkgs.mkShell {
            nativeBuildInputs = tools;
            buildInputs = libraries;
            shellHook = versions + pkgs.lib.optionalString linux ''
              export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath libraries}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
            '';
          };
          check =
            pkgs.runCommand "makepad-kit-toolchain-check"
              {
                nativeBuildInputs = tools;
                buildInputs = libraries;
              }
              ''
                {
                  ${versions}
                  rustfmt --version
                  cargo clippy --version
                  rust-analyzer --version
                  cargo nextest --version
                  ${pkgs.lib.optionalString linux ''
                    clang --version
                    pkg-config --exists x11 wayland-client alsa egl gstreamer-1.0
                  ''}
                } >"$out"
              '';
          formatter = pkgs.nixfmt-tree;
        }
      );
    in
    {
      devShells = forSystems (system: { default = environments.${system}.shell; });
      checks = forSystems (system: { stable-toolchain = environments.${system}.check; });
      formatter = forSystems (system: environments.${system}.formatter);
    };
}
