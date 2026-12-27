# SidebarRow

A section in a side column: its icon, its name, its count; the open one on thick glass.

**Selector**: `button[gbtSidebarRow], a[gbtSidebarRow]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The section's name. |
| `icon` | `string \| null` | `null` | Its icon. |
| `iconColor` | `string \| null` | `null` | The icon's own colour (a folder's). |
| `subtitle` | `string` | `''` | A second line; the row is taller. |
| `detail` | `string` | `''` | At its end: a count. |
| `current` | `boolean` | `false` | The open one. |
| `indent` | `number` | `0` | How far within its parent, in pixels. |
| `warning` | `string` | `''` | Something to look at in it: a dot, and what it is for a screen reader. |

## Example

```html
<div style="width:240px">
  <button gbtSidebarRow type="button" title="Today" icon="calendar" detail="4" [current]="true"></button>
  <button gbtSidebarRow type="button" title="Notes" icon="folder" iconColor="#3a7bd5"></button>
  <button gbtSidebarRow type="button" title="Holidays" icon="folder" [indent]="14" detail="12"></button>
  <button gbtSidebarRow type="button" title="Work" subtitle="marie@example.org" icon="mail" warning="Sign in again"></button>
</div>
```

## Accessibility

Native buttons or links; for rows that open and close, `gbt-tree` gives the keyboard of a tree.
