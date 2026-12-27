# PresenceDot

The dot of a person's presence; each state has its own shape, not only its colour.

**Selector**: `gbt-presence-dot`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `presence` | `Presence` | `required` | Green, a yellow moon, red and barred, grey and hollow. |
| `label` | `string` | `''` | What it means, for a screen reader; empty when the text says it. |
| `size` | `number` | `12` | Its diameter, in pixels. |
| `ground` | `string \| null` | `null` | The colour behind it: its rim's. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-presence-dot presence="online" label="Online" size="18" />
  <gbt-presence-dot presence="away" label="Away" size="18" />
  <gbt-presence-dot presence="busy" label="Busy" size="18" />
  <gbt-presence-dot presence="offline" label="Offline" size="18" />
</div>
```

## Accessibility

With `label`, an image; without, ignored: write the presence in the text.
