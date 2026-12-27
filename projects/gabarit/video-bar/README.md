# VideoBar

The bar of a video: play, where it is, how long it lasts. On a dark ground, whatever the theme.

**Selector**: `gbt-video-bar`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it moves in, for a screen reader. |
| `share` | `number` | `0` | Where one is, from 0 to 1. |
| `at` | `string` | `''` | The same, in time. |
| `length` | `string` | `''` | How long it lasts. |
| `(seek)` | `number` |  | One goes elsewhere in the video, from 0 to 1. |

## Example

```html
<gbt-video-bar label="Position in the video" [share]="0.3" at="0:12" length="1:40" style="width:380px"><button gbtMediaButton type="button" icon="pause" ink="#fff" ground="rgb(255 255 255 / 14%)" aria-label="Pause"></button></gbt-video-bar>
```

## Accessibility

A native range, said by its time.
