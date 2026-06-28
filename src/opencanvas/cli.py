from __future__ import annotations

import argparse
import sys

from . import __version__
from . import app, scheduler
from .config import edit_config, load_config, reset_config, show_config
from .paths import AppPaths


def parser() -> argparse.ArgumentParser:
    result = argparse.ArgumentParser(
        prog="opencanvas",
        description="Museum-powered daily wallpapers that preserve the artwork's composition.",
    )
    result.add_argument("--version", action="version", version=f"%(prog)s {__version__}")
    commands = result.add_subparsers(dest="command", required=True)

    commands.add_parser("doctor", help="Inspect dependencies, paths, and wallpaper backends")

    bootstrap = commands.add_parser("bootstrap", help="Build or expand the local painting library")
    bootstrap.add_argument("--count", type=int, default=100)
    bootstrap.add_argument("--max-gb", type=float, default=None)

    apply_cmd = commands.add_parser("apply", help="Apply today's painting")
    apply_cmd.add_argument("--force", action="store_true")

    commands.add_parser("rerender", help="Redraw and reapply the current painting")

    current = commands.add_parser("current", help="Show current artwork metadata")
    current.add_argument("--open", action="store_true", dest="open_page")

    commands.add_parser("reject-current", help="Exclude the current painting and choose another")
    commands.add_parser("stats", help="Show catalog and storage statistics")

    cleanup = commands.add_parser("cleanup", help="Delete stale rendered and partial files")
    cleanup.add_argument("--keep-rendered", type=int, default=14)

    install = commands.add_parser("install", help="Install the user systemd timer")
    install.add_argument("--time", default=None)
    commands.add_parser("uninstall", help="Remove the user systemd units")

    config = commands.add_parser("config", help="Manage the TOML configuration")
    config_commands = config.add_subparsers(dest="config_command", required=True)
    init = config_commands.add_parser("init")
    init.add_argument("--force", action="store_true")
    config_commands.add_parser("show")
    config_commands.add_parser("path")
    config_commands.add_parser("edit")
    config_commands.add_parser("validate")

    return result


def main(argv: list[str] | None = None) -> int:
    arguments = parser().parse_args(argv)
    paths = AppPaths.discover()
    paths.ensure()

    try:
        if arguments.command == "doctor":
            info = app.doctor(paths)
            print("OpenCanvas diagnostic")
            print("=" * 72)
            print(f"Canvas:            {info['canvas']}")
            print(f"Config:            {info['config']}")
            print(f"Data:              {info['data']}")
            print(f"Selected backend:  {info['selected_backend']}")
            print("Backends:")
            for name, available in info["backends"].items():
                print(f"  {name:<12} {'available' if available else 'unavailable'}")
            print(f"Legacy catalog:    {'found' if info['legacy_exists'] else 'not found'}")
        elif arguments.command == "bootstrap":
            app.bootstrap(paths, arguments.count, arguments.max_gb)
        elif arguments.command == "apply":
            app.apply(paths, force=arguments.force)
        elif arguments.command == "rerender":
            app.rerender(paths)
        elif arguments.command == "current":
            row = app.current(paths, open_page=arguments.open_page)
            if not row:
                print("No painting has been selected yet.")
            else:
                print(f"Title:   {row['title']}")
                print(f"Artist:  {row['artist']}")
                print(f"Date:    {row['artwork_date'] or 'Unknown'}")
                print(f"Place:   {row['place'] or 'Unknown'}")
                print(f"Museum:  {row['museum']}")
                print(f"Source:  {row['object_url'] or row['image_url']}")
        elif arguments.command == "reject-current":
            key = app.reject_current(paths)
            print(f"Excluded {key}")
        elif arguments.command == "stats":
            info = app.stats(paths)
            print(f"Catalog entries:      {info['catalog']:,}")
            print(f"Downloaded paintings: {info['downloaded']:,}")
            print(f"Screen-compatible:    {info['compatible']:,}")
            print(f"Excluded:             {info['excluded']:,}")
            print(f"Broken/unavailable:   {info['broken']:,}")
            print(f"Image storage:        {info['bytes'] / 1024**3:.2f} GiB")
        elif arguments.command == "cleanup":
            print(f"Removed {app.cleanup(paths, arguments.keep_rendered)} file(s).")
        elif arguments.command == "install":
            config = load_config(paths)
            daily_time = arguments.time or str(config["schedule"]["daily_time"])
            service, timer = scheduler.install(paths, daily_time)
            print(f"Installed {service}")
            print(f"Installed {timer}")
        elif arguments.command == "uninstall":
            scheduler.uninstall(paths)
            print("Removed OpenCanvas systemd units. Artwork data was preserved.")
        elif arguments.command == "config":
            if arguments.config_command == "init":
                reset_config(paths, arguments.force)
                print(paths.config_file)
            elif arguments.config_command == "show":
                print(show_config(paths), end="")
            elif arguments.config_command == "path":
                print(paths.config_file)
            elif arguments.config_command == "edit":
                return edit_config(paths)
            elif arguments.config_command == "validate":
                load_config(paths)
                print("Configuration is valid.")
        return 0
    except KeyboardInterrupt:
        print("Interrupted.", file=sys.stderr)
        return 130
    except Exception as exc:
        print(f"OpenCanvas: {exc}", file=sys.stderr)
        return 1
