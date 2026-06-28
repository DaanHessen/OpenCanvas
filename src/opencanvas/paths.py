from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path


@dataclass(frozen=True)
class AppPaths:
    config_dir: Path
    config_file: Path
    data_dir: Path
    originals_dir: Path
    rendered_dir: Path
    database_file: Path
    state_file: Path
    current_file: Path
    state_dir: Path
    log_file: Path
    systemd_user_dir: Path
    legacy_data_dir: Path
    legacy_config_file: Path

    @classmethod
    def discover(cls) -> "AppPaths":
        home = Path.home()
        config_home = Path(os.environ.get("XDG_CONFIG_HOME", home / ".config")).expanduser()
        data_home = Path(os.environ.get("XDG_DATA_HOME", home / ".local/share")).expanduser()
        state_home = Path(os.environ.get("XDG_STATE_HOME", home / ".local/state")).expanduser()

        config_dir = config_home / "opencanvas"
        data_dir = Path(os.environ.get("OPENCANVAS_HOME", data_home / "opencanvas")).expanduser()
        state_dir = state_home / "opencanvas"

        return cls(
            config_dir=config_dir,
            config_file=config_dir / "config.toml",
            data_dir=data_dir,
            originals_dir=data_dir / "originals",
            rendered_dir=data_dir / "rendered",
            database_file=data_dir / "catalog.sqlite3",
            state_file=data_dir / "state.json",
            current_file=data_dir / "current.jpg",
            state_dir=state_dir,
            log_file=state_dir / "opencanvas.log",
            systemd_user_dir=config_home / "systemd/user",
            legacy_data_dir=data_home / "museum-wallpaper",
            legacy_config_file=config_home / "museum-wallpaper/config.json",
        )

    def ensure(self) -> None:
        for path in (
            self.config_dir,
            self.data_dir,
            self.originals_dir,
            self.rendered_dir,
            self.state_dir,
            self.systemd_user_dir,
        ):
            path.mkdir(parents=True, exist_ok=True)
