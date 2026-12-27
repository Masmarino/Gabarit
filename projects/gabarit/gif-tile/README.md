# GifTile

An animated picture in a conversation, marked "GIF".

**Selector**: `gbt-gif-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `picture` | `string \| null` | `null` | The picture's address; without it, it is on its way. |
| `label` | `string` | `'GIF'` | What it shows. |
| `width` | `number` | `240` | Its width, in pixels. |
| `height` | `number` | `160` | Its height, in pixels. |
| `radius` | `number` | `14` | Its corners. |
| `missing` | `string` | `''` | In its place, why it cannot be seen. |

## Example

```html
<div style="display:flex;gap:1rem">
  <gbt-gif-tile width="160" height="100" />
  <gbt-gif-tile width="160" height="100" missing="This GIF is no longer available" />
</div>
```
