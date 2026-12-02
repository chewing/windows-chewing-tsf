{
  crane,
  lib,
  llvmMingw,
  target ? "x86_64-pc-windows-gnullvm",
  nightly ? true,
}:
let
  fs = lib.fileset;
  version = (fromTOML (builtins.readFile ../Cargo.toml)).workspace.package.version;
  craneLib = crane.overrideToolchain (
    p:
    p.rust-bin.stable.latest.default.override {
      targets = [
        "x86_64-pc-windows-gnullvm"
        "aarch64-pc-windows-gnullvm"
        "i686-pc-windows-gnullvm"
      ];
    }
  );
  commonArgs = {
    pname = "chewing-tip";
    strictDeps = true;
    CHEWING_BUILD_TYPE = if nightly then "development" else "stable";
    RUSTFLAGS = "-Ctarget-feature=+crt-static";
    CARGO_BUILD_TARGET = target;
    TARGET_CC = "${llvmMingw}/bin/clang";
    RC = "${llvmMingw}/bin/llvm-rc";
    src = fs.toSource {
      root = ../.;
      fileset = fs.unions [
        ../Cargo.lock
        ../Cargo.toml
        ../crates
        ../tip
        ../xtask
      ];
    };
    cargoVendorDir = craneLib.vendorCargoDeps {
      outputHashes = {
        "git+https://codeberg.org/chewing/libchewing.git#9856979e4f458b3e155f7345a9f41437a8e5d41c" =
          "sha256-4t23whkCMTgCMDXmsQCQkKfxZwd2yInRcgnEZopDP3Q=";
      };
      cargoLock = ../Cargo.lock;
    };
    nativeBuildInputs = [
      llvmMingw
    ];
    cargoBuildExtraArgs =
      if target == "x86_64-pc-windows-gnullvm" then "-p chewing_tip -p tsfreg" else "-p chewing_tip";
    doNotPostBuildInstallCargoBinaries = true;
    doCheck = false;
    installPhaseCommand = ''
      mkdir $out
      cp target/${target}/release/{*.dll,*.exe} $out/
    '';
  };
  cargoArtifacts = craneLib.buildDepsOnly commonArgs;
in
craneLib.buildPackage commonArgs // {
  inherit cargoArtifacts;
  inherit version;
}
