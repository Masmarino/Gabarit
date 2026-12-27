# MiniPlayer

What plays: the bar at the bottom of a page, and the sheet in the colours of the cover, with its position and its switches.

## `gbt-mini-player`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `label` | `string` | `required` | What a click does, for a screen reader: it holds the title. |
| `(opened)` | `void` |  | One opens what plays. |

## `gbt-now-playing`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `tint` | `string` | `'#5a4a6e'` | The colour of the cover. |
| `label` | `string` | `required` | What it is, for a screen reader. |

## `gbt-playing-title`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `compact` | `boolean` | `false` | On one line, above the queue. |

## `gbt-scrubber`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it moves in, for a screen reader. |
| `share` | `number` | `0` | Where one is, from 0 to 1. |
| `elapsed` | `string` | `''` | The time gone. |
| `left` | `string` | `''` | The time left. |
| `mark` | `string` | `''` | Between the two: the quality of the sound. |
| `(seek)` | `number` |  | One goes elsewhere in the track, from 0 to 1. |

## `button[gbtPlayerToggle]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `on` | `boolean \| null` | `null` | On or off; without it, a button that opens something. |
| `note` | `string` | `''` | Beside its icon: what is left of a timer. |

## `gbt-player-note`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before it, when the sound goes elsewhere. |

## Example

```html
<div style="display:grid;gap:16px;width:360px">
  <gbt-now-playing label="Now playing" tint="#7a4e9c">
    <gbt-playing-title title="Harbour" subtitle="Lea Martin"><gbt-artwork [size]="180" tint="#7a4e9c" /></gbt-playing-title>
    <gbt-scrubber foot label="Position" [share]="0.4" elapsed="1:12" left="-2:03" mark="Lossless" />
    <div foot style="display:flex;justify-content:center;gap:8px">
      <button gbtPlayerToggle type="button" icon="shuffle" [on]="true" aria-label="Shuffle"></button>
      <button gbtPlayerToggle type="button" icon="repeat" [on]="false" aria-label="Repeat"></button>
      <button gbtPlayerToggle type="button" icon="clock" note="12 min" aria-label="Timer, 12 min"></button>
    </div>
    <gbt-player-note foot icon="monitor">Living room</gbt-player-note>
  </gbt-now-playing>
  <gbt-mini-player title="Harbour" subtitle="Lea Martin" label="Harbour, Lea Martin: open the player"><gbt-artwork cover [size]="34" [radius]="6" tint="#7a4e9c" /><button gbtMediaButton type="button" icon="pause" aria-label="Pause"></button><button gbtMediaButton type="button" icon="skip-forward" aria-label="Next"></button></gbt-mini-player>
</div>
```

## Accessibility

Open the sheet in a `gbt-modal` or a dialog of your own: it is a region, not a dialog. The position is a native range, said by its time.
