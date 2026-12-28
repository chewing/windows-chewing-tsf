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
    rev = "ae59a7e689a8cafa2a7f4761448e00d56a1e20cb";
    fetchSubmodules = true;
    fetchLFS = true;
    hash = "sha256-SUupuPv99DrB1v+bPa4oz2orCelzQFpj8kvmcWu1sQQ=";
  };

  cargoDeps = rustPlatform.fetchCargoVendor {
    inherit (finalAttrs) pname version src;
    hash = "sha256-1VdcNhfPTGJmbq8stle0785g8HxpxStXDZ+lFXvE8mg=";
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
