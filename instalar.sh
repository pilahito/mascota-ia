#!/usr/bin/env bash
# Instalador fácil de MascotaIA en español.
# Detecta tu gestor de paquetes y te ofrece el camino correcto.
# Nunca usa sudo sin preguntarte antes y enseñarte el comando exacto.
set -u

VERSION="0.11.0"
REPO="https://github.com/pilahito/mcpet"
DIR="$(cd "$(dirname "$0")" && pwd)"

echo "🐾 MascotaIA $VERSION — instalador fácil"
echo

preguntar() {
  # $1 = pregunta. Devuelve 0 si dice que sí.
  printf '%s [s/N] ' "$1"
  read -r respuesta
  case "$respuesta" in
    s|S|si|sí|Si|SI|y|Y) return 0 ;;
    *) return 1 ;;
  esac
}

ejecutar() {
  echo
  echo "Voy a ejecutar:"
  echo "  $*"
  if preguntar "¿Lo ejecuto?"; then
    "$@"
  else
    echo "Vale, no ejecuto nada. Puedes copiar el comando y hacerlo tú."
    exit 0
  fi
}

if command -v pacman >/dev/null 2>&1; then
  echo "Detectado: Arch / CachyOS / TitanOS (pacman)."
  if pacman -Si mascota-ia >/dev/null 2>&1; then
    echo "El paquete mascota-ia está en tus repositorios."
    ejecutar sudo pacman -S mascota-ia
  elif [ -f "$DIR/packaging/arch/PKGBUILD" ] && command -v makepkg >/dev/null 2>&1; then
    echo "Todavía no está en los repos oficiales ni en AUR."
    echo "Camino fácil local: compilar e instalar con makepkg -si"
    echo "(makepkg te pedirá tu contraseña solo para instalar el paquete ya compilado)."
    ejecutar bash -c "cd '$DIR/packaging/arch' && makepkg -si"
  else
    echo "No encontré el PKGBUILD junto a este script."
    echo "Descarga la release desde $REPO/releases y repite desde la carpeta descomprimida."
    exit 1
  fi
elif command -v apt >/dev/null 2>&1; then
  echo "Detectado: Debian / Ubuntu (apt)."
  DEB="$(ls "$DIR"/packaging/mascota-ia_*_amd64.deb 2>/dev/null | head -n1)"
  if [ -n "${DEB:-}" ]; then
    echo "Paquete encontrado: $DEB"
    ejecutar sudo apt install "$DEB"
  elif apt-cache show mascota-ia >/dev/null 2>&1; then
    ejecutar sudo apt install mascota-ia
  else
    echo "No hay .deb junto a este script ni paquete en tus repositorios."
    echo "Descarga mascota-ia_${VERSION}_amd64.deb desde $REPO/releases"
    echo "y luego:  sudo apt install ./mascota-ia_${VERSION}_amd64.deb"
    exit 1
  fi
elif command -v dnf >/dev/null 2>&1; then
  echo "Detectado: Fedora (dnf). Todavía no hay paquete .rpm oficial."
  echo "Camino fácil: instalar el binario de la release en tu usuario, sin sudo:"
  echo "  mkdir -p ~/.local/bin && cp mascota-ia ~/.local/bin/"
  echo "Descarga la release desde $REPO/releases"
  exit 0
else
  echo "No detecté pacman, apt ni dnf."
  echo "Descarga la release desde $REPO/releases o compila desde el código:"
  echo "  cargo build --release && ./target/release/mascota-ia"
  exit 1
fi

echo
echo "✅ Listo. Abre MascotaIA desde tu menú de aplicaciones o con:  mascota-ia"
