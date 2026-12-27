# DayDisc

A day of a small calendar in a form.

**Selector**: `gbt-day-disc`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | The whole date, for a screen reader. |
| `number` | `number` | `required` | The day's number. |
| `chosen` | `boolean` | `false` | The chosen day: a full disc. |
| `today` | `boolean` | `false` | Today: in the accent. |
| `outside` | `boolean` | `false` | Of the month before, or of the one after. |
| `(choose)` | `void` |  | It is clicked. |

## Example

```html
<div style="display:flex;gap:.25rem">
  <gbt-day-disc label="Sunday 30 November" [number]="30" [outside]="true" />
  <gbt-day-disc label="Monday 1 December" [number]="1" />
  <gbt-day-disc label="Tuesday 2 December" [number]="2" [today]="true" />
  <gbt-day-disc label="Wednesday 3 December" [number]="3" [chosen]="true" />
</div>
```

## Accessibility

`label` carries the whole date; today is `aria-current="date"`.
