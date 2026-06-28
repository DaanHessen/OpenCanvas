from __future__ import annotations

import datetime as dt
import sys
import threading
from pathlib import Path

_LOCK = threading.Lock()


def log(path: Path, message: str, *, error: bool = False) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    stamp = dt.datetime.now().isoformat(timespec="seconds")
    line = f"[{stamp}] {message}"
    with _LOCK:
        print(line, file=sys.stderr if error else sys.stdout, flush=True)
        with path.open("a", encoding="utf-8") as handle:
            handle.write(line + "\n")
