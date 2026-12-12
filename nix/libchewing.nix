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
    rev = "cb582fe284659f02db6f483af8759953194d485a";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-iG8irDQeFu8G4baUf9horjgsjsCpWZBWJapPUzm0ojc=";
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
