# CallBar

A call and what surrounds it: its state, its bar of buttons, the way in, what one shares, the zoom of a shared screen.

## `gbt-call-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it holds, for a screen reader. |

## `button[gbtCallControl]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `look` | `'on' \| 'off' \| 'leave'` | `'off'` | What it cuts is on, off, or it leaves the call. |

## `gbt-call-status`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `'lock'` | Its icon. |
| `live` | `boolean` | `false` | The call is on. |
| `trailing` | `string` | `''` | At the end: how many. |

## `gbt-call-lobby`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The room. |
| `icon` | `string` | `'volume'` | Its icon. |
| `who` | `string` | `''` | Who is there, or that nobody is. |
| `note` | `string` | `''` | What protects it. |

## `gbt-share-panel`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it asks. |
| `detail` | `string` | `''` | What others will see. |

## `button[gbtSourceTile]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The screen or the window. |
| `icon` | `string` | `'monitor'` | Holds the place of the picture until it comes. |
| `picture` | `string \| null` | `null` | The address of its picture. |

## `gbt-zoom-controls`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `level` | `string` | `''` | How much, written in the middle; nothing at rest. |
| `least` | `boolean` | `false` | Nothing left to zoom out of. |
| `most` | `boolean` | `false` | Nothing left to zoom into. |
| `outLabel` | `string` | `'Zoom out'` | The name of its minus. |
| `fitLabel` | `string` | `'back to the whole image'` | What the middle does. |
| `inLabel` | `string` | `'Zoom in'` | The name of its plus. |
| `(step)` | `'out' \| 'fit' \| 'in'` |  | One zooms out, in, or goes back to the whole image. |

## Example

```html
<div style="width:400px;background:#0e0d0c;border-radius:14px;overflow:hidden">
  <gbt-call-status live trailing="3 people">End-to-end encrypted</gbt-call-status>
  <gbt-call-lobby title="Living room" who="Marie and Hugo" note="End-to-end encrypted"><gbt-avatar face name="Marie Curie" /><gbt-avatar face name="Hugo Petit" /></gbt-call-lobby>
  <gbt-share-panel title="Share your screen" detail="Everyone in the room will see it." style="margin:0 12px 12px"><div style="display:flex"><button gbtSourceTile type="button" title="Whole screen"></button><button gbtSourceTile type="button" title="Notes" icon="file"></button></div></gbt-share-panel>
  <gbt-zoom-controls level="×1.5" style="margin:0 12px 12px" />
  <gbt-call-bar label="Call"><button gbtCallControl type="button" icon="mic" look="on" aria-label="Microphone"></button><button gbtCallControl type="button" icon="video-off" aria-label="Camera"></button><button gbtCallControl type="button" icon="phone" look="leave" aria-label="Leave"></button></gbt-call-bar>
</div>
```

## Accessibility

Give each control its name and, for what it cuts, `aria-pressed`. Dark whatever the theme.
