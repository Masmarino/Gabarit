# LibraryRow

Music in a list: a shelf of the library, an album, a track, a track of the queue.

## `button[gbtLibraryRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it opens. |
| `icon` | `string` | `required` | Before its title. |

## `button[gbtMediaRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |

## `button[gbtTrackRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `number` | `string` | `''` | In an album: its number, in place of a cover. |
| `rank` | `string` | `''` | Its place in a chart, over its cover. |
| `duration` | `string` | `''` | How long it lasts. |
| `playing` | `boolean` | `false` | The one that plays. |

## `button[gbtQueueRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Its title. |
| `subtitle` | `string` | `''` | Who it is by. |
| `current` | `boolean` | `false` | The one that plays. |

## Example

```html
<div style="display:grid;gap:4px;width:340px">
  <button gbtLibraryRow type="button" icon="music" title="Albums"></button>
  <button gbtMediaRow type="button" title="Night walk" subtitle="Lea Martin"><gbt-artwork [size]="48" tint="#7a4e9c" /></button>
  <button gbtTrackRow type="button" number="1" title="First light" subtitle="Lea Martin" duration="3:24"></button>
  <button gbtTrackRow type="button" number="2" title="Harbour" subtitle="Lea Martin" duration="4:02" playing></button>
  <button gbtTrackRow type="button" rank="1" title="Blue hour" subtitle="Paul Noir" duration="2:51"><gbt-artwork [size]="40" [radius]="4" tint="#2f6f8f" /></button>
  <div style="background:#2a2030;border-radius:12px;padding:8px">
    <button gbtQueueRow type="button" title="Harbour" subtitle="Lea Martin" current><gbt-artwork [size]="36" [radius]="4" tint="#7a4e9c" /></button>
    <button gbtQueueRow type="button" title="Blue hour" subtitle="Paul Noir"><gbt-artwork [size]="36" [radius]="4" tint="#2f6f8f" /></button>
  </div>
</div>
```

## Accessibility

Native buttons, named by what they show; the track that plays carries `aria-current`.
