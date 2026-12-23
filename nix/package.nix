{
  lib,
  stdenv,
  rustPlatform,
  makeWrapper,
  wayland,
  libxkbcommon,
  libx11,
  libxcursor,
  libxi,
  libxrandr,
  libxinerama,
  libxcb,
  libglvnd,
  vulkan-loader,
}:

let
  runtimeLibs = [
    wayland
    libxkbcommon
    libx11
    libxcursor
    libxi
    libxrandr
    libxinerama
    libxcb
    libglvnd
    vulkan-loader
  ];
in

rustPlatform.buildRustPackage {
  pname = "icesweep";
  version = "0.1.0";

  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../src
      ../packaging
      ../README.md
    ];
  };

  cargoLock.lockFile = ../Cargo.lock;

  nativeBuildInputs = [ makeWrapper ];

  postInstall = ''
    install -Dm644 ${../packaging/icesweep.desktop} \
      $out/share/applications/icesweep.desktop
    for size in 16 32 48 64 128 256; do
      install -Dm644 ${../packaging}/icesweep-$size.png \
        $out/share/icons/hicolor/''${size}x''${size}/apps/icesweep.png
    done
    install -Dm644 ${../README.md} $out/share/doc/icesweep/README.md
    wrapProgram $out/bin/icesweep \
      --prefix LD_LIBRARY_PATH : ${lib.makeLibraryPath runtimeLibs}
  '';

  meta = {
    description = "Windows 7 style Minesweeper built with Rust and iced";
    mainProgram = "icesweep";
    platforms = lib.platforms.linux;
  };
}
