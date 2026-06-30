<!-- PROJECT SHIELDS -->
[![Contributors][contributors-shield]][contributors-url]
[![Forks][forks-shield]][forks-url]
[![Stargazers][stars-shield]][stars-url]
[![Issues][issues-shield]][issues-url]
[![project_license][license-shield]][license-url]
[![LinkedIn][linkedin-shield]][linkedin-url]

<!-- PROJECT LOGO -->
<br />
<div align="center">
  <h3 align="center">OpenCanvas</h3>

  <p align="center">
    Museum-powered daily wallpapers for Linux desktops, built natively in Rust.
    <br />
    <a href="https://github.com/daanh/OpenCanvas"><strong>Explore the docs »</strong></a>
    <br />
    <br />
    <a href="https://github.com/daanh/OpenCanvas/issues/new?labels=bug&template=bug-report---.md">Report Bug</a>
    &middot;
    <a href="https://github.com/daanh/OpenCanvas/issues/new?labels=enhancement&template=feature-request---.md">Request Feature</a>
  </p>
</div>

<!-- TABLE OF CONTENTS -->
<details>
  <summary>Table of Contents</summary>
  <ol>
    <li>
      <a href="#about-the-project">About The Project</a>
      <ul>
        <li><a href="#built-with">Built With</a></li>
      </ul>
    </li>
    <li>
      <a href="#getting-started">Getting Started</a>
      <ul>
        <li><a href="#prerequisites">Prerequisites</a></li>
        <li><a href="#installation">Installation</a></li>
      </ul>
    </li>
    <li><a href="#configuration">Configuration</a></li>
    <li><a href="#roadmap">Roadmap</a></li>
    <li><a href="#contributing">Contributing</a></li>
    <li><a href="#license">License</a></li>
  </ol>
</details>

<!-- ABOUT THE PROJECT -->
## About The Project

OpenCanvas transforms your Linux desktop into an ever-changing art gallery. Every day, it intelligently downloads high-resolution classical masterpieces from museum APIs (like the Cleveland Museum of Art), processes them, draws elegant metadata captions using anti-aliased font rendering, and seamlessly sets them as your wallpaper.

Built natively in Rust, it is extremely fast, highly customizable, and completely window-manager agnostic (supporting both Wayland and X11 natively with smart fallbacks).

### Built With

* [![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://rust-lang.org)
* [![SQLite](https://img.shields.io/badge/SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white)](https://sqlite.org/)

<!-- GETTING STARTED -->
## Getting Started

Follow these simple steps to get OpenCanvas up and running on your machine.

### Prerequisites

You must have Rust installed to build the project from source, or use an Arch-based distribution to install via the AUR. OpenCanvas relies on your system's native wallpaper daemon. It will automatically attempt to use whichever daemon is available.

* Supported Wayland Backends: `swaybg`, `swww`, `hyprpaper`, `waypaper`, `awww`
* Supported X11 Backends: `feh`, `nitrogen`, `xwallpaper`
* Supported Desktop Environments: GNOME, KDE Plasma, XFCE, Cinnamon, MATE

### Installation

#### Arch Linux (AUR)
If you are on an Arch-based distribution, you can install OpenCanvas directly via your AUR helper:
```sh
yay -S opencanvas
```

#### From Source (Cargo)
1. Clone the repo
   ```sh
   git clone https://github.com/daanh/OpenCanvas.git
   ```
2. Build and install via Cargo
   ```sh
   cd OpenCanvas
   cargo install --path .
   ```

### Setup & Automation

Once installed, you can generate your local database of paintings:
```sh
opencanvas bootstrap
```

To run OpenCanvas once and apply a new wallpaper immediately:
```sh
opencanvas apply
```

To install the automated daily rotation (via Systemd User Timers):
```sh
opencanvas install --time 08:00
```
*Note: This automatically creates `opencanvas.timer` to rotate your wallpaper daily at 8:00 AM, and `opencanvas-restore.service` to seamlessly restore your wallpaper upon system reboot.*

<!-- CONFIGURATION -->
## Configuration

OpenCanvas is highly customizable. Configuration is stored at `~/.config/opencanvas/config.toml`. 

Run `opencanvas config init` to generate the default configuration file.

### Advanced Customization Options

* **Crop Modes**: Control how paintings are selected. Under `[selection]`, set `mode = "strict"` to only download paintings that perfectly match your monitor's aspect ratio, or `mode = "any"` to allow all paintings.
* **Generative Borders**: OpenCanvas draws a sleek container around the painting metadata. Under `[caption]`, set `border = "auto"` to have OpenCanvas sample the pixels of the painting and generate an average color for the border, making every container uniquely blend with the art.

<!-- ROADMAP -->
## Roadmap

- [x] Initial Rust Rewrite
- [x] Wayland & X11 Cross-Compatibility
- [x] Anti-aliased text and container rendering
- [x] Systemd timer and restore-on-boot integration
- [ ] Support for additional Museum APIs (Rijksmuseum, Met)

See the [open issues](https://github.com/daanh/OpenCanvas/issues) for a full list of proposed features (and known issues).

<!-- CONTRIBUTING -->
## Contributing

Contributions are what make the open source community such an amazing place to learn, inspire, and create. Any contributions you make are **greatly appreciated**.

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

<!-- LICENSE -->
## License

Distributed under the MIT License. See `LICENSE` for more information.

<!-- MARKDOWN LINKS & IMAGES -->
[contributors-shield]: https://img.shields.io/github/contributors/daanh/OpenCanvas.svg?style=for-the-badge
[contributors-url]: https://github.com/daanh/OpenCanvas/graphs/contributors
[forks-shield]: https://img.shields.io/github/forks/daanh/OpenCanvas.svg?style=for-the-badge
[forks-url]: https://github.com/daanh/OpenCanvas/network/members
[stars-shield]: https://img.shields.io/github/stars/daanh/OpenCanvas.svg?style=for-the-badge
[stars-url]: https://github.com/daanh/OpenCanvas/stargazers
[issues-shield]: https://img.shields.io/github/issues/daanh/OpenCanvas.svg?style=for-the-badge
[issues-url]: https://github.com/daanh/OpenCanvas/issues
[license-shield]: https://img.shields.io/github/license/daanh/OpenCanvas.svg?style=for-the-badge
[license-url]: https://github.com/daanh/OpenCanvas/blob/master/LICENSE
[linkedin-shield]: https://img.shields.io/badge/-LinkedIn-black.svg?style=for-the-badge&logo=linkedin&colorB=555
[linkedin-url]: https://linkedin.com/in/daanhessen
