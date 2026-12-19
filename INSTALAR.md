# Instalar MascotaIA / Install MascotaIA / 安装 MascotaIA

Versión / Version / 版本：**0.11.0** · https://github.com/pilahito/mcpet

> **Nota honesta:** MascotaIA todavía **no está en los repositorios
> oficiales** de Arch/CachyOS, Debian ni Ubuntu, ni en AUR. Entrar ahí
> requiere publicación y revisión de cada distribución; no es
> automático. Hasta entonces, los comandos de abajo instalan el
> paquete local de la release, que es igual de fácil.
>
> **Honest note:** MascotaIA is **not yet in the official
> repositories** of Arch/CachyOS, Debian or Ubuntu, nor in AUR.
> Getting in requires submission and review by each distribution; it
> is not automatic. Until then, the commands below install the local
> release package, which is just as easy.
>
> **诚实说明：** MascotaIA **尚未进入** Arch/CachyOS、Debian 或
> Ubuntu 的官方仓库，也不在 AUR 中。进入官方仓库需要向各发行版
> 提交并通过审核，并非自动完成。在此之前，下面的命令安装
> release 中的本地软件包，同样简单。

## La forma más fácil / Easiest way / 最简单的方法

Descarga la release, descomprime y ejecuta el instalador en español.
Él detecta pacman/apt/dnf, te enseña el comando exacto y **nunca usa
sudo sin preguntarte**.

Download the release, unzip it and run the installer. It detects
pacman/apt/dnf, shows you the exact command and **never uses sudo
without asking**.

下载 release、解压并运行安装脚本。它会检测 pacman/apt/dnf，
显示确切命令，并且**绝不会在未询问时使用 sudo**。

```bash
./instalar.sh
```

## Arch / CachyOS / TitanOS (pacman)

Cuando esté publicado, será así de fácil / Once published / 发布后：

```bash
sudo pacman -S mascota-ia        # repositorios oficiales
yay -S mascota-ia                # AUR, si se publica allí
```

Hoy, instalación local desde el PKGBUILD incluido:

```bash
cd packaging/arch
makepkg -si
```

`makepkg` compila en tu usuario y solo pide contraseña para instalar
el paquete ya compilado. El `PKGBUILD` está listo para AUR; antes de
publicarlo hay que poner el `sha256sums` real (`makepkg -g`).

## Debian / Ubuntu (apt)

```bash
sudo apt install ./mascota-ia_0.11.0_amd64.deb
```

Descarga el `.deb` de la release
(https://github.com/pilahito/mcpet/releases) o usa el que va en
`packaging/` dentro del zip. Para desinstalar:

```bash
sudo apt remove mascota-ia
```

## Fedora (dnf)

Todavía no hay paquete `.rpm`. Instala el binario en tu usuario, sin
sudo:

```bash
mkdir -p ~/.local/bin
cp mascota-ia ~/.local/bin/
mascota-ia
```

## Desde el código / From source / 从源码

Requiere Rust estable:

```bash
cargo build --release
./target/release/mascota-ia
```

## Después de instalar / After installing / 安装后

- Abre **MascotaIA** desde el menú de aplicaciones o con `mascota-ia`.
- La mascota queda suelta por la pantalla; clic derecho abre el menú
  radial kawaii.
- Conecta Claude o agy desde el panel **Conexiones**.
- En Hyprland, atajo recomendado para el click-through:
  `bind = SUPER, F8, exec, mascota-ia interactuar`

Licencia: MIT. Arte propio generado para MascotaIA; créditos en
`CREDITOS.md`.
