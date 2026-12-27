# NumberStepper

A number to raise or lower: its title, and two buttons on either side of the value. For the steps of a path, use `Stepper`.

**Selector**: `gbt-number-stepper`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What is counted. |
| `value (two-way)` | `number` | `0` | The number. |
| `min` | `number` | `0` | The least it can be. |
| `max` | `number` | `100` | The most it can be. |
| `disabled` | `boolean` | `false` | Greyed out, out of reach. |

## Example

```html
<div style="width:280px">
  <gbt-number-stepper label="People" [value]="4" min="2" max="12" />
</div>
```

## Accessibility

A `spinbutton`: the arrows, Home and End change it; the two buttons are for the pointer only.
