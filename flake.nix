{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs";
  };

  outputs = {nixpkgs, ...}: let
    system = "x86_64-linux";
    pkgs = import nixpkgs { inherit system; };

    libraries = with pkgs; [
      pkg-config
      glfw
      libGL
      xorg.libX11
      wayland
    ];
  in {
    devShells.${system}.default = pkgs.mkShell {
      buildInputs = libraries;

      LD_LIBRARY_PATH = "${pkgs.lib.makeLibraryPath libraries}";
    };
  };
}
