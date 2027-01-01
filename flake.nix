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
            pkgs.binaryen
            pkgs.cargo-nextest
            (pkgs.python3.withPackages (py: [ py.pillow ]))
          ] ++ pkgs.lib.optionals linux [
            pkgs.gitMinimal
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
            python3 -c 'from PIL import ImageCms'
            ${pkgs.lib.optionalString linux "git --version"}
          '';
        in
        {
          shell = pkgs.mkShell {
            nativeBuildInputs = tools;
            buildInputs = libraries;
            shellHook = versions + pkgs.lib.optionalString linux ''
              # Resolve dlopen dependencies in the executable. A shell-wide
              # LD_LIBRARY_PATH can mix host glibc and Nix's runtime.
              export NIX_LDFLAGS="''${NIX_LDFLAGS:-} -rpath ${pkgs.lib.makeLibraryPath libraries}"
            '';
          };
          # Maintainers only. The native app uses the checked-in resource.
          fontShell = pkgs.mkShell {
            packages = [
              (pkgs.python3.withPackages (py: [
                py.fonttools
                py.pillow
              ]))
            ];
            GEIST_SOURCE = pkgs.fetchurl {
              url = "https://raw.githubusercontent.com/google/fonts/87a44ad3d4535f7b3a5a715a08e8944f144afd06/ofl/geist/Geist%5Bwght%5D.ttf";
              hash = "sha256-c4lOBEjK6QqStsL4cyt7uay3uUxBi/9Vna1KGOHellk=";
            };
            NOTO_SANS_SC_SOURCE = pkgs.fetchurl {
              url = "https://raw.githubusercontent.com/google/fonts/87a44ad3d4535f7b3a5a715a08e8944f144afd06/ofl/notosanssc/NotoSansSC%5Bwght%5D.ttf";
              hash = "sha256-owQYEaeMNhsd5Q+VPIBeAkSVHCHFvUEvcjLvDYma8No=";
            };
            shellHook = ''
              python3 -c 'import fontTools; print("fontTools", fontTools.__version__)'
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
                  wasm-opt --version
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
      devShells = forSystems (
        system:
        { default = environments.${system}.shell; }
        // nixpkgs.lib.optionalAttrs (system == "aarch64-darwin") {
          fonts = environments.${system}.fontShell;
        }
      );
      checks = forSystems (system: { stable-toolchain = environments.${system}.check; });
      formatter = forSystems (system: environments.${system}.formatter);
    };
}
