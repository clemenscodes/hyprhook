{
  craneLibrary,
  installShellFiles,
  name,
  source,
}:
let
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
in
craneLibrary.buildPackage {
  inherit (workspace) version;
  pname = "hyprhook";
  src = source;
  strictDeps = true;
  doCheck = false;
  cargoExtraArgs = "--package ${name}";
  nativeBuildInputs = [ installShellFiles ];
  env = {
    CARGO_BUILD_RUSTFLAGS = "-C strip=symbols";
  };
  postInstall = ''
    installShellCompletion --cmd hyprhook \
      --bash <("$out/bin/hyprhook" completions bash) \
      --fish <("$out/bin/hyprhook" completions fish) \
      --zsh <("$out/bin/hyprhook" completions zsh)
  '';
  meta.mainProgram = "hyprhook";
}
