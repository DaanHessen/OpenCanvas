# Contributing

1. Create a focused branch.
2. Add or update tests for behavioural changes.
3. Run `pytest` and `ruff check .`.
4. Keep providers and wallpaper backends isolated behind their existing interfaces.
5. Do not add copyrighted image assets to the repository.

Bug reports should include `opencanvas doctor` output, the selected backend, the desktop environment, and the relevant log excerpt from `~/.local/state/opencanvas/opencanvas.log`.
