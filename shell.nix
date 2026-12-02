{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  packages = [
    pkgs.rustup
    pkgs.gcc
    pkgs.qemu
    pkgs.OVMF.fd
    pkgs.mtools
    pkgs.dosfstools
    pkgs.gnumake
    pkgs.git
  ];

  shellHook = ''
    export OVMF_FD="${pkgs.OVMF.fd}/FV/OVMF.fd"
    echo "libreowws: usa ./scripts/build.sh y ./scripts/run-qemu.sh"
  '';
}
