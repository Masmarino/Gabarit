# PageBand

The head of a page (an icon on a square of liquid glass, the title, the sentence), and the header of a window laid in the page.

## `gbt-page-band`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | The page's icon. |
| `title` | `string` | `required` | Its title. |
| `summary` | `string` | `''` | What it is for, in one sentence. |

## `gbt-window-header`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The window's title. |
| `subtitle` | `string` | `''` | Under it. |
| `icon` | `string \| null` | `null` | Before it. |

## Example

```html
<div style="width:460px">
  <gbt-window-header title="Settings" subtitle="Marie" icon="settings"><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-window-header>
  <gbt-page-band icon="bell" title="Notifications" summary="What reaches you, and when." />
</div>
```
