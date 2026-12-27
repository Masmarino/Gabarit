# FileTile

A file: joined to a message, a card one opens, a chip before it leaves.

## `gbt-file-tile`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The file's name. |
| `detail` | `string` | `''` | Its size. |
| `icon` | `string` | `'file'` | Its kind's icon. |

## `button[gbtFileCard], a[gbtFileCard]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The file's name. |
| `detail` | `string` | `''` | Its size. |
| `icon` | `string` | `'file'` | Its kind's icon. |

## `gbt-file-chip`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The file's name. |
| `detail` | `string` | `''` | Its size. |
| `icon` | `string` | `'file'` | Its kind's icon. |
| `dropped` | `boolean` | `false` | Set aside: it will not go. |

## Example

```html
<div style="display:grid;gap:10px;width:340px;justify-items:start">
  <gbt-file-tile name="Quote.pdf" detail="120 KB" style="justify-self:stretch"><button gbtMediaButton type="button" icon="download" aria-label="Save Quote.pdf"></button></gbt-file-tile>
  <button gbtFileCard type="button" aria-label="Open the file, 2 MB" name="A very long name of a file for a small card.pdf" detail="2 MB"></button>
  <gbt-file-chip name="Quote.pdf" detail="120 KB" />
  <gbt-file-chip name="Video.mov" detail="2 GB" [dropped]="true" />
</div>
```

## Accessibility

`FileCard` is a native button or link, read as the name and the size.
