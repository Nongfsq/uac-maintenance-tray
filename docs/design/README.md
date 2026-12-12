# Design

| Path | What it is | Status |
|---|---|---|
| [experience.md](experience.md) | Surfaces, grid, glyphs, motion tokens, keyboard | canonical |
| [screenshots/](screenshots/) | Every surface, rendered offscreen from the Rust code (dark theme, English and Chinese) | generated |
| [boards/](boards/) | The *shield controls* mock-ups from the design canvas: tray panel, setup, states, motion | source, historical once the code moves on |

When the code and a board disagree, the code and `experience.md` win; update the board or
leave it as a record of the design.

## Screenshots

`cargo test` renders every surface, in both themes and languages, to `target/ui-shots/`
(the `ui::tests` module). To refresh the committed set after a UI change, copy the dark
renders over the files here:

```powershell
foreach ($f in Get-ChildItem docs/design/screenshots) {
  $name = $f.Name -replace '\.png$', '-dark.png'
  Copy-Item "target/ui-shots/$name" $f.FullName
}
```

## Boards

The `.dc.html` files are design-canvas boards. They load the canvas runtime
(`support.js`), so they render on the canvas, not as plain pages. They keep the exact
path data of every glyph (`src/glyph.rs` copies it) and the interaction states each control
was designed with.
