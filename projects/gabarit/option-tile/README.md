# OptionTile

One choice among several, shown as it will look: a tile, a disc, a frame, a pill, a line.

**Selector**: `gbt-option-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `look` | `'tile' \| 'disc' \| 'frame' \| 'pill' \| 'row'` | `'tile'` | A drawing over its name, a disc or a frame alone, words in a pill, a line ticked once chosen. |
| `label` | `string` | `required` | The choice's name. |
| `name` | `string` | `required` | The group's name, the same for every choice of it. |
| `chosen` | `boolean` | `false` | The chosen one. |
| `locked` | `string` | `''` | What it asks for: dimmed, it cannot be chosen. |
| `(choose)` | `void` |  | It is chosen. |

## Example

```html
<div role="radiogroup" aria-label="Look" style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;width:400px">
  <gbt-option-tile name="look" label="Sea" [chosen]="true"><gbt-artwork [size]="64" label="" /></gbt-option-tile>
  <gbt-option-tile name="look" label="Gold" locked="With the subscription"><gbt-artwork [size]="64" label="" /></gbt-option-tile>
  <gbt-option-tile name="look" look="disc" label="Red" [chosen]="true"><gbt-disc size="28" color="#a63d2f" /></gbt-option-tile>
  <gbt-option-tile name="look" look="disc" label="Green"><gbt-disc size="28" color="#2a6b4f" /></gbt-option-tile>
  <gbt-option-tile name="look" look="pill" label="Mono" [chosen]="true" />
  <gbt-option-tile name="look" look="row" label="Always" [chosen]="true" style="width:100%" />
</div>
```

## Accessibility

A native radio button: put the choices of a group in an element with `role="radiogroup"` and a name.
