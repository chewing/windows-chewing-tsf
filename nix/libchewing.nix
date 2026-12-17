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
    rev = "e90df2f9a2dc7c07158f7b059a6548117194d0e7";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-aKxIw2pKFjSMDCJjZKuTZXlBA0LZTHMiYyMrD4FtyQE=";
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
