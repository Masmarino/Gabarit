# DisclosureHeader

The small titles of a side column: one that folds what follows, one that only names it.

## `gbt-disclosure-header`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it folds. |
| `open (two-way)` | `boolean` | `true` | What follows shows. |
| `after` | `boolean` | `false` | Under a list, "3 done": the chevron points where the rest unfolds. |

## `gbt-sidebar-label`

## Example

```html
<div style="display:grid;gap:12px;width:220px">
  <gbt-sidebar-label>Projects</gbt-sidebar-label>
  <gbt-disclosure-header title="camille@example.com"><button gbtMediaButton type="button" icon="refresh-cw" [size]="22" [iconSize]="12" aria-label="Refresh"></button></gbt-disclosure-header>
  <gbt-disclosure-header title="Archive" [open]="false" />
  <gbt-disclosure-header title="3 done" [open]="false" after />
</div>
```

## Accessibility

A button that says whether what follows shows; its own buttons stand beside it, not in it.
