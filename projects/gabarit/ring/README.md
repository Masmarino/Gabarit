# Ring

A ring around a picture: a space's photo, a story to see.

**Selector**: `gbt-ring`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string \| null` | `null` | Any CSS colour; without one, the ring only keeps its place. |
| `gap` | `number` | `0` | Between the ring and the picture, in pixels. |

## Example

```html
<gbt-ring color="var(--accent)" gap="4">
  <span style="width:40px;height:40px;border-radius:50%;background:var(--bg-track)"></span>
</gbt-ring>
```
