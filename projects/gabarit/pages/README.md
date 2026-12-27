# ReadingPage

Whole screens without their content: one column to read, a page beside its column, the settings of an application, a window of a single page.

## `gbt-reading-page`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `width` | `number` | `760` | The width of its column at most, in pixels. |
| `margin` | `number` | `40` | On its sides, in pixels. |
| `top` | `number` | `36` | Above, in pixels. |

## `gbt-sided-page`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `sideLabel` | `string` | `required` | What its column holds, for a screen reader. |
| `sideWidth` | `number` | `240` | The width of its column, in pixels. |

## `gbt-settings-page`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `sectionsLabel` | `string` | `required` | What its column lists, for a screen reader. |
| `section` | `string` | `required` | The open section: the page rises a little when it changes. |
| `page` | `TemplateRef<unknown>` | `required` | The page of the open section. |

## `gbt-window-page`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The window's title. |

## Example

```html
<div style="display:grid;gap:14px;width:480px">
  <gbt-settings-page style="height:230px" sectionsLabel="Settings" section="sounds" [page]="sounds">
    <button sections gbtSidebarRow type="button" icon="volume" title="Sounds" current></button>
    <button sections gbtSidebarRow type="button" icon="lock" title="Privacy"></button>
  </gbt-settings-page>
  <ng-template #sounds><gbt-form title="Sounds"><gbt-form-section note="Calls always ring."><gbt-form-row>Bell</gbt-form-row></gbt-form-section></gbt-form></ng-template>
  <gbt-sided-page style="height:120px" sideLabel="Folders" [sideWidth]="160">
    <button side gbtSidebarRow type="button" icon="folder" title="Holidays" current></button>
    <gbt-reading-page [top]="12" [margin]="16"><p style="margin:0">Boots, a torch, the map.</p></gbt-reading-page>
  </gbt-sided-page>
  <gbt-window-page style="height:120px" title="Welcome"><gbt-button text="Start" /></gbt-window-page>
</div>
```

## Accessibility

One `main` a page: `gbt-window-page` has its own, the others go in the application shell.
