# Bench

A project desk for KDE Plasma 6. Pick a project, press Enter, and the editor, terminal, dev server and browser settle into place.

[Türkçe](README.tr.md)

- Finds the projects in your projects folder and puts the one you worked on last at the top.
- Shows the type, branch and number of uncommitted changes. It never writes to the repository.
- Shows running servers next to the project they belong to, including ones Bench did not start.
- The browser opens once the server really answers. If the server goes down, its log stays in the window.
- **Remember this layout:** arrange the windows as you like and the project always opens that way.
- Each project can open on its own virtual desktop.
- **Close all** closes only the windows and server that Bench opened.

You can also set a command to run in the terminal when it opens. The interface is in Turkish.

## Install

```bash
./kur.sh
```

Needs Plasma 6 on Wayland and Rust to build. Known editors: VS Code, VSCodium, Cursor, Antigravity, Zed, Kate. `./kaldir.sh` removes it.

## Tests

`cargo test -p bench-cekirdek` covers the core. `testler/oturum.sh` arranges real windows in an invisible KWin session; it needs the `dene` helper from [Stash](https://github.com/oktayyavuz/stash).

## License

[GPL-3.0](LICENSE)
