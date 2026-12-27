# VolumeSlider

A volume on a dark ground: a call, a player. White whatever the theme.

**Selector**: `gbt-volume-slider`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it sets, for a screen reader. |
| `level (two-way)` | `number` | `1` | From 0 to 1. |

## Example

```html
<div style="width:220px;padding:1rem;background:#1d1a17">
  <gbt-volume-slider label="Volume" [level]="0.6" />
</div>
```

## Accessibility

A native range: the arrows move it by 5 %.
