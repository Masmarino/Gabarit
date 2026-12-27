# ProgressBar

How far something has gone, as a thin rounded bar. For a measure among others, use `GaugeBar`.

**Selector**: `gbt-progress-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `share` | `number` | `required` | How far it has gone, from 0 to 1. |
| `label` | `string` | `required` | What is under way, for a screen reader. |
| `height` | `number` | `6` | Its height, in pixels. |
| `color` | `string \| null` | `null` | The filled part's colour. |
| `from` | `string \| null` | `null` | The filled part goes from this colour to its own. |
| `glow` | `number` | `0` | The light the filled part gives around it, in pixels. |

## Example

```html
<div style="display:grid;gap:1rem;width:240px">
  <gbt-progress-bar label="Download" [share]="0.4" />
  <gbt-progress-bar label="Storage" [share]="0.75" from="var(--color-success-vivid-base)" height="10" glow="6" />
</div>
```

## Accessibility

`role="progressbar"`, its value in percent, named by `label`.
