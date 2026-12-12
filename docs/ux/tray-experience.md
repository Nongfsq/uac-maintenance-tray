# Tray experience

Design artifact (interactive mock-ups of the panel, setup, states and motion):
<https://claude.ai/artifact/E7UTGSL5WScCuLKQGpsWLk>

The visual language follows frun: DWM transient backdrop, rounded corners, system accent,
the same theme tokens and easing. Text is the system font (Segoe UI Variable, else Segoe
UI); frun's embedded font is not bundled.

## Principle: labels, not sentences

The state is read from the shield (fill and mark) and its colour. Every surface shows at
most one short line of words per element. There are no subtitles, row hints or
explanations in the tray. The one sentence the product keeps is the risk line under the
setup switch, because it is the user's informed consent.

## Surfaces

All sizes are logical pixels, scaled by the monitor's DPI.

**Tray icon.** A shield drawn at runtime: filled with a bolt when prompts are off; an
outline with a dot when they are on, a `!` when changed elsewhere, a slash when UAC is
disabled. The tooltip is the status line.

**Panel** (360 wide, opens beside the tray, 12 from the taskbar edge):

| Part | Height | Content |
|---|---|---|
| Header | 56 | shield, app name |
| Status card | 64 | badge with the shield mark, one status line |
| Rows | 4 × 48 | *Silent elevation* switch, *Start with Windows* switch, *Theme* segment, *Language* segment |
| Footer | 48 | *Uninstall…* (danger), *Quit* |
| Confirm footer | 88 | *Restore UAC and remove?*, *Cancel*, *Uninstall* |

`status_error` replaces the status line in the danger colour when Windows refuses a write.
With UAC disabled the silent switch is dimmed and inert.

**Menu** (right-click, 208 wide, 36 per item): *Open*, *Silent elevation* (check mark),
*Quit*.

**Setup** (440 wide, centred, header drags the window):

- Form: title; two one-line items with icons (*Install to Program Files*, *Start with
  Windows as administrator*); the *Turn UAC prompts off* switch, on by default, with the
  risk line under it while on; one message line when needed (declined, failed with code,
  not an administrator); *Cancel* and *Install* (or *Update*).
- Waiting: spinner and *Waiting for Windows…* while the UAC prompt is up.
- Done: check badge, *Installed*, *Done*.

**Notifications.** Two balloons only: the value was changed elsewhere, and removed.

## Motion

Easing `cubic-bezier(.2, .8, .2, 1)` for every transition. When Windows animations are off
(`SPI_GETCLIENTAREAANIMATION`), values jump to their targets.

| Token | ms | Used for |
|---|---|---|
| open | 120 | panel and setup fade in with an 8 px rise |
| close | 80 | layered fade out |
| switch | 160 | knob travel and fill |
| segment | 180 | selected pill slide |
| status | 140 | status line cross-fade with an 8 px slide |
| hover | 110 | hover fill |
| height | 140 | panel and setup height changes |
| spin | 900 | one spinner turn |

## Keyboard

Tab and Shift+Tab move focus (drawn as a ring), Up and Down too in the panel; Enter or
Space activates; Esc closes the panel or setup (not while Windows is asking).
