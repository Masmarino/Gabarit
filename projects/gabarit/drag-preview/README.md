# DragPreview

What follows the pointer while one drags something: its name, or how many there are.

**Selector**: `gbt-drag-preview`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string \| null` | `null` | Before its name. |
| `tint` | `string \| null` | `null` | Of glass, edged with this colour, for what one puts elsewhere in the same bar. |

## Example

```html
<div style="display:flex;gap:12px"><gbt-drag-preview icon="mail">3 mails</gbt-drag-preview><gbt-drag-preview icon="folder" tint="#7a4e9c">Friends</gbt-drag-preview></div>
```

## Accessibility

Say the drag, and offer the same move by keyboard (a menu).
