# ProgressRing

How far something has gone, or what is left of it, on a ring. What is put in it stands in its middle.

**Selector**: `gbt-progress-ring`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `share` | `number` | `required` | How far it has gone, or what is left of it, from 0 to 1. |
| `label` | `string` | `required` | What it measures, for a screen reader. |
| `size` | `number` | `40` | Its diameter, in pixels. |
| `thickness` | `number` | `4` | The stroke's thickness. |
| `color` | `string \| null` | `null` | The done part's colour. |
| `square` | `boolean` | `false` | Square ends. |

## Example

```html
<div style="display:flex;gap:2rem;align-items:center">
  <gbt-progress-ring label="Download" [share]="0.3" />
  <gbt-progress-ring label="Timer" [share]="0.6" size="120" thickness="8">12:30</gbt-progress-ring>
</div>
```

## Accessibility

`role="progressbar"`, its value in percent, named by `label`.
