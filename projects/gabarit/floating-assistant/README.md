# FloatingBubble

An assistant always at hand: the bubble one moves over the page, the disc where one drops it to hide it, the pointed panel of its talk.

## `button[gbtFloatingBubble]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `size` | `number` | `56` | Its side, in pixels. |
| `docked` | `boolean` | `false` | Put away among the buttons of a field. |

## `gbt-drop-disc`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'x'` | What one does by dropping there. |
| `near` | `boolean` | `false` | What one drags is near: it grows and lights up. |

## `gbt-pointed-panel`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `side` | `'top' \| 'right' \| 'bottom' \| 'left'` | `'left'` | The side its point goes out of. |
| `at` | `number \| null` | `null` | How far along that side, in pixels; the middle without it. |
| `label` | `string` | `required` | What it holds, for a screen reader. |

## Example

```html
<div style="display:flex;gap:24px;align-items:center;padding:12px">
  <button gbtFloatingBubble type="button" aria-label="Open the assistant"><gbt-icon name="sparkles" /></button>
  <gbt-pointed-panel label="Assistant" style="width:220px"><p style="margin:14px">How can I help?</p></gbt-pointed-panel>
  <gbt-drop-disc />
  <gbt-drop-disc [near]="true" />
</div>
```

## Accessibility

The application keeps where they are and moves them; give another way to hide the bubble than dragging it (its menu).
