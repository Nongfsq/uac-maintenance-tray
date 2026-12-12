# Tray experience

The canonical description of what the tray, its settings page, its menu and setup look
like and how they move. The code (`src/ui.rs`, `src/glyph.rs`) implements this file; the
[screenshots](screenshots/) are rendered from that code. The interactive mock-ups it came
from are in [boards/](boards/) (see [design/README.md](README.md)).

The visual language follows frun: DWM transient backdrop, rounded corners, system accent,
the same theme tokens and easing. Text is the system font (Segoe UI Variable, else Segoe
UI); frun's embedded font is not bundled.

## Principle: controls, not sentences

Every state is shown by a control: the shield switch's position, fill, ring and mark. A
surface carries at most one word per control. What a control means lives in its bubble,
which appears above it on hover and on keyboard focus. The states are explained once, in
the legend on the settings page.

## Glyphs

One family, drawn at runtime from path data on a 24-unit grid (`src/glyph.rs`, copied
from the design canvas): a shield notched at the top, and marks inside it. No stock icon
set is used.

| Glyph | Where |
|---|---|
| shield + bolt | silent (prompts off): tray icon filled, knob, legend, menu |
| shield + dot | ask (prompts on) |
| shield + `!` | changed elsewhere, refused, not an administrator |
| shield + slash | UAC disabled (`EnableLUA = 0`) |
| shield + sunrise | start with Windows; the setup *Logon* tile |
| half-filled shield | theme |
| shield + 文 strokes | language |
| shield + four dots | the state legend |
| dashed shield + minus | uninstall |
| shield + cross | quit |
| small shield on a plinth | the setup *Program Files* tile |
| dial | settings |
| curved chevron | back |

## Grid

Logical pixels, scaled by the monitor's DPI. Panel: 360 wide, 16 inset, icon column
centred at x 28, text from x 52, right edge at 344, rows of 48, header 56. Type sizes:
16 semibold (the state word, setup title), 14 (rows, buttons), 12 (chips, bubbles).
Radii: 16 for the switch and rail, 12 for tiles and knobs, 8 for buttons, 6 for chips.

## Surfaces

**Tray icon.** The shield at the size Windows asks for, with the state's mark. Its
tooltip is the long state name (*UAC prompts off* …).

**Panel, main page** (96 high, opens beside the tray, 12 from the taskbar edge): one row.

- The shield switch, 280 × 64. Its knob is a 56 tile carrying the shield, with 216 of
  travel. One word sits in the free side of the track: *Silent*, *Ask*, *Reverted*,
  *UAC disabled* or *Refused*. Silent: accent-tinted track, accent knob, bolt.
  Ask: plain track, raised knob, dot. Reverted or refused: danger rings and `!`; pressing
  turns silent elevation back on. UAC disabled: hatched track, inert.
- The settings tile, 40 × 64, the switch's height and radius.

**Panel, settings page** (313 high): back chevron and *Settings*; four rows: *Start with
Windows* (switch), *Theme* (three swatches: system split on the diagonal, light, dark),
*Language* (chips *A文*, *A*, *文*), *States* (four badges whose bubbles name and explain
each state); a divider; the uninstall glyph (danger) and the quit glyph. Uninstall asks
once in the same footer: *Restore UAC and remove?*, *Cancel*, *Uninstall*. The selected
chip has an accent ring 2 outside its edge.

**Menu** (right-click, 208 wide, 36 per item, glyph column at 16): *Open*, *Silent
elevation* (with a check), *Quit*.

**Setup** (440 × 264, centred, the header drags the window):

- Three 120 × 104 tiles: *Program Files* and *Logon* say what install does (bubbles give
  the full sentence); the third is the choice, *Silent* or *Ask*, with a small pill switch.
  While silent is chosen a red `!` chip sits in its corner; its bubble is the risk.
- One install rail, 392 × 56, aligned with the tiles. There is no Cancel button: Esc or
  closing the window cancels. Pressing the rail slides its shield across and the shield
  traces its own outline while Windows asks; on success it fills, a check draws in,
  *Installed* shows, and the window fades out by itself. If Windows says no, the shield
  springs back with a short shake and a danger `!`; the bubble says why. Without an
  administrator account the rail is hatched and inert, and its bubble says so.

**Bubbles.** One small popup above the control (below it when the screen ends), never
activated and click-through: an optional bold title line and one sentence.

**Notifications.** Two balloons only: the value was changed elsewhere, and removed.

## Motion

Easing `cubic-bezier(.2, .8, .2, 1)` for every transition. When Windows animations are off
(`SPI_GETCLIENTAREAANIMATION`), values jump to their targets.

| Token | ms | Used for |
|---|---|---|
| open | 120 | panel and setup fade in with an 8 px rise |
| close | 80 | panel layered fade out |
| switch | 160 | knob travel and fill, setup tile |
| page | 160 | settings page in, with a 12 px slide |
| status | 140 | the state word fades in |
| hover | 110 | hover fills, the rail's 4 px nudge |
| height | 140 | panel height between pages |
| rail | 220 | the install shield sliding across |
| spin | 900 | one lap of the tracing shield |
| check | 160 | the check drawing into the filled shield |
| shake | 320 | the rail when Windows says no |
| setup close | 160 | setup fade out, 900 after success |

## Keyboard

Tab and Shift+Tab move focus (an accent ring 2 outside the control), Up and Down too in
the panel; a focused control shows its bubble. Enter or Space activates. Esc goes back from
settings, then closes the panel; in setup it cancels (not while Windows is asking).
