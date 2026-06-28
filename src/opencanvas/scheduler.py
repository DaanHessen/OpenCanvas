from __future__ import annotations

import re
import shutil
import subprocess
import sys
from pathlib import Path

from .paths import AppPaths


def install(paths: AppPaths, daily_time: str) -> tuple[Path, Path]:
    if not re.fullmatch(r"(?:[01]\d|2[0-3]):[0-5]\d", daily_time):
        raise ValueError("Time must use HH:MM in 24-hour format")
    paths.ensure()
    service = paths.systemd_user_dir / "opencanvas.service"
    timer = paths.systemd_user_dir / "opencanvas.timer"

    executable = shutil.which("opencanvas")
    if executable:
        command = f"{executable} apply"
    else:
        command = f"{sys.executable} -m opencanvas apply"

    service.write_text(
        f"""[Unit]\nDescription=Render and apply the daily OpenCanvas painting\nAfter=graphical-session.target\nPartOf=graphical-session.target\n\n[Service]\nType=oneshot\nExecStart={command}\nNice=10\nIOSchedulingClass=idle\nTimeoutStartSec=5min\n""",
        encoding="utf-8",
    )
    timer.write_text(
        f"""[Unit]\nDescription=Choose a new OpenCanvas painting every day\n\n[Timer]\nOnCalendar=*-*-* {daily_time}:00\nPersistent=true\nAccuracySec=1min\n\n[Install]\nWantedBy=timers.target\n""",
        encoding="utf-8",
    )

    wants = paths.systemd_user_dir / "graphical-session.target.wants"
    wants.mkdir(parents=True, exist_ok=True)
    link = wants / service.name
    link.unlink(missing_ok=True)
    link.symlink_to(service)

    _systemctl(["daemon-reload"])
    _systemctl(["enable", "--now", timer.name])
    return service, timer


def uninstall(paths: AppPaths) -> None:
    service = paths.systemd_user_dir / "opencanvas.service"
    timer = paths.systemd_user_dir / "opencanvas.timer"
    _systemctl(["disable", "--now", timer.name], check=False)
    _systemctl(["stop", service.name], check=False)
    (paths.systemd_user_dir / "graphical-session.target.wants" / service.name).unlink(missing_ok=True)
    service.unlink(missing_ok=True)
    timer.unlink(missing_ok=True)
    _systemctl(["daemon-reload"], check=False)


def _systemctl(arguments: list[str], check: bool = True) -> None:
    result = subprocess.run(
        ["systemctl", "--user", *arguments],
        text=True,
        capture_output=True,
        check=False,
    )
    if check and result.returncode != 0:
        raise RuntimeError(result.stderr or result.stdout)
