{
  description = "Windows 7 style Minesweeper built with Rust and iced";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

  outputs =
    { self, nixpkgs }:
    let
      systems = [
        "x86_64-linux"
        "aarch64-linux"
      ];
      forAllSystems =
        f: nixpkgs.lib.genAttrs systems (system: f (import nixpkgs { inherit system; }));
    in
    {
      packages = forAllSystems (
        pkgs:
        let
          icesweep = pkgs.callPackage ./nix/package.nix { };
        in
        {
          inherit icesweep;
          default = icesweep;
        }
      );

      apps = forAllSystems (
        pkgs:
        let
          icesweep = pkgs.callPackage ./nix/package.nix { };
        in
        {
          default = {
            type = "app";
            program = "${icesweep}/bin/icesweep";
          };
          icesweep = {
            type = "app";
            program = "${icesweep}/bin/icesweep";
          };
        }
      );

      overlays.default = final: prev: {
        icesweep = final.callPackage ./nix/package.nix { };
      };
    };
}
