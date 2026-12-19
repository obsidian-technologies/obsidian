# ObsidianOS Themes

The M4 framebuffer desktop ships two software themes:

- `obsidian-dark.theme` — default.
- `obsidian-light.theme` — press `F4` inside the desktop to cycle.

Each file uses simple `key=value` pairs with 24-bit `RRGGBB` colors. The WM
currently keeps the active palette in static memory for fast framebuffer draws;
these files are the authoritative human-readable definitions and are mirrored
by `THEMES` in `gui/src/desktop.rs`.
