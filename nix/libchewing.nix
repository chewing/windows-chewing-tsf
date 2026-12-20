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
    rev = "078d4645fad22b567b98d789675a26d9a9537160";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-XeI/TNiLsDWoJpnhgGxixDuEsVLsXXr48/OcCrDEazo=";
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
