# MediaTile

A photo or a video in a thread: its frame, its colour until it is there, its play sign.

**Selector**: `gbt-media-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `width` | `number` | `280` | Its width, in pixels. |
| `height` | `number` | `210` | Its height, in pixels. |
| `picture` | `string \| null` | `null` | The address of the picture, or of the first one of the video. |
| `label` | `string` | `''` | What the picture shows. |
| `shades` | `readonly [string, string] \| null` | `null` | Its ground until the picture is there: two colours. |
| `video` | `boolean` | `false` | A video, with its play sign. |
| `caption` | `string` | `''` | In its corner: its length, its size. |

## Example

```html
<div style="display:grid;gap:12px">
  <gbt-media-tile [width]="260" [height]="170" [shades]="['#c98f5a', '#5a3f6e']" label="A sunset" />
  <gbt-media-tile [width]="260" [height]="150" video caption="1:24" />
</div>
```

## Accessibility

Wrap it in a button when it opens the picture, and say what it opens.
