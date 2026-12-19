{
  stdenv,
  fetchFromCodeberg,
  cmake,
  corrosion,
  rustPlatform,
  cargo,
  rustc,
}:

stdenv.mkDerivation (finalAttrs: {
  pname = "libchewing";
  version = "0.14.0-rc.3";

  src = fetchFromCodeberg {
    owner = "chewing";
    repo = "libchewing";
    rev = "c130b32051f38ca7e6a23dfda458a95f03cfd78c";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-FgD/biasXfi6EdgmgBy2rzqoN9c5J5AjlyI0zpIGWS0=";
  };

  cargoDeps = rustPlatform.fetchCargoVendor {
    inherit (finalAttrs) pname version src;
    hash = "sha256-wenT0DnDnw4apFMunbbmtWznUQ4cJhkXlalpPR1H8j0=";
  };

  nativeBuildInputs = [
    cmake
    rustPlatform.cargoSetupHook
    cargo
    rustc
  ];

  buildInputs = [
    corrosion
  ];
})
