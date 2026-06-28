# Architecture

OpenCanvas uses small modules with explicit responsibilities.

- `config.py`: TOML defaults, validation, and user configuration
- `paths.py`: XDG paths and legacy locations
- `database.py`: SQLite schema and migrations
- `providers/`: museum metadata providers
- `selection.py`: aspect-ratio compatibility policy
- `renderer.py`: wallpaper composition and caption drawing
- `backends.py`: desktop-specific wallpaper setters
- `scheduler.py`: user systemd service and timer installation
- `app.py`: application workflows
- `cli.py`: command-line interface

## Provider interface

A provider returns normalized dictionaries containing:

- source and source ID
- title, artist, date, place, and museum
- object and image URLs
- source width and height
- highlight status

Providers should filter licensing before returning records.

## Wallpaper backend interface

A backend implements:

- `available()`
- `apply(path, config)`

The automatic selector considers the current desktop environment and installed commands. Users can bypass detection with `wallpaper.backend` or define a custom command.

## Compatibility selection

OpenCanvas computes how much image area a centered fill crop removes. Paintings above `selection.max_crop_percent` remain cached but are excluded from rotation.

## Packaging

The `src/` layout keeps imports deterministic during development and makes distro packaging straightforward. The included installer uses a user-local virtual environment and does not modify the system Python installation.
