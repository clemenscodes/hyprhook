{ inputs, ... }:
let
  inherit (inputs) self;

  nixosModules = {
    hyprhook = import ./nixosModules/hyprhook { inherit self; };
    default = nixosModules.hyprhook;
  };
in
{
  systems = [ "x86_64-linux" ];

  flake = { inherit nixosModules; };

  perSystem =
    { system, ... }:
    let
      pkgs = import inputs.nixpkgs {
        inherit system;
        overlays = [
          inputs.rust-overlay.overlays.default
          (import ./overlays)
        ];
      };

      rustToolchain = pkgs.rust-bin.fromRustupToolchainFile ../../rust-toolchain.toml;

      craneLibrary = (inputs.crane.mkLib pkgs).overrideToolchain rustToolchain;

      crateSource = import ../lib/crate_source {
        inherit (pkgs) lib;
        inherit self;
      };

      cratePaths = import ../lib/crate_paths {
        inherit (pkgs) lib;
        inherit self;
      };

      crateDefinition =
        directory:
        let
          crate = import ../../${directory}/nix // {
            inherit directory;
          };
        in
        crate // { paths = cratePaths crate; };

      crates = map crateDefinition (
        pkgs.lib.filter (pkgs.lib.hasPrefix "crates/") (pkgs.lib.importTOML ../../Cargo.toml)
        .workspace.members
      );

      hyprhookCrate = crateDefinition "crates/hyprhook/presentation/command_line";

      formatter = pkgs.nixfmt-tree;

      packages = {
        gates = pkgs.callPackage ./packages/gates {
          inherit craneLibrary;
          lockFile = ../../Cargo.lock;
        };
        hyprhook = pkgs.callPackage ./packages/hyprhook {
          inherit craneLibrary;
          inherit (hyprhookCrate) name;
          source = crateSource hyprhookCrate;
        };
        default = packages.hyprhook;
      };

      devShells = {
        default = pkgs.callPackage ./devShells/hyprhook {
          inherit formatter rustToolchain;
          inherit (packages) gates;
        };
      };

      checks = pkgs.callPackages ./checks {
        inherit
          craneLibrary
          crateSource
          crates
          self
          ;
        inherit (packages) gates;
        outputNames =
          map (name: "${name} package") (pkgs.lib.attrNames packages)
          ++ map (name: "${name} shell") (pkgs.lib.attrNames devShells)
          ++ map (name: "${name} nixos") (pkgs.lib.attrNames nixosModules)
          ++ [ "formatter formatter" ];
      };
    in
    {
      _module.args = { inherit pkgs; };

      inherit
        formatter
        packages
        devShells
        checks
        ;
    };
}
