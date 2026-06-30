# Maintainer: Daan Hessen <daanh@example.com>
pkgname=opencanvas
pkgver=0.1.0
pkgrel=1
pkgdesc="Museum-powered daily wallpapers for Linux desktops"
arch=('x86_64' 'aarch64' 'i686')
url="https://github.com/daanh/OpenCanvas"
license=('MIT')
depends=('glibc' 'gcc-libs')
optdepends=(
    'swaybg: Native Wayland wallpaper rendering'
    'hyprpaper: Hyprland wallpaper rendering'
    'swww: Animated Wayland wallpaper rendering'
    'feh: X11 wallpaper rendering'
    'nitrogen: X11 wallpaper rendering'
)
makedepends=('cargo')
provides=('opencanvas')
conflicts=('opencanvas-git')

# In a real AUR submission, this points to your GitHub release tarball
source=("$pkgname-$pkgver.tar.gz::https://github.com/daanh/OpenCanvas/archive/refs/tags/v$pkgver.tar.gz")
sha256sums=('SKIP')

build() {
  cd "OpenCanvas-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  export CARGO_TARGET_DIR=target
  cargo build --locked --release
}

check() {
  cd "OpenCanvas-$pkgver"
  export RUSTUP_TOOLCHAIN=stable
  cargo test --locked
}

package() {
  cd "OpenCanvas-$pkgver"
  install -Dm0755 -t "$pkgdir/usr/bin/" "target/release/$pkgname"
  install -Dm644 LICENSE "$pkgdir/usr/share/licenses/$pkgname/LICENSE"
}
