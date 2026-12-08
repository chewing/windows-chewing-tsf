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
    rev = "3a792257fa21c531323a089b90350a48eb399889";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-ucfDh9dRy0bess3MVx16lBJX7q2CP1V5DyWj/I8OjbY=";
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
