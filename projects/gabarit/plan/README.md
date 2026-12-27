# LitCard

What one can take, and how far one has come: a lit card, a plan to choose, the steps of a path.

## `gbt-lit-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `color` | `string \| null` | `null` | Its edge and its light; the accent without. |

## `gbt-plan-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | The plan's name. |
| `price` | `string` | `required` | What it costs. |
| `period` | `string` | `''` | "per month". |
| `group` | `string` | `required` | The group's name, the same for every plan of it. |
| `chosen` | `boolean` | `false` | The chosen one. |
| `color` | `string \| null` | `null` | Of its edge and of its tick once chosen; the accent without. |
| `(choose)` | `void` |  | It is chosen. |

## `gbt-path-step`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | The step's name. |
| `detail` | `string` | `''` | What it gives. |
| `state` | `'ahead' \| 'reached' \| 'here'` | `'ahead'` | How far it is: ahead, reached, or reached and where one is. |
| `color` | `string \| null` | `null` | The path's colour; the accent without. |
| `reachedLabel` | `string` | `'reached'` | Said by a screen reader once it is reached. |

## Example

```html
<div style="display:grid;gap:14px;width:400px">
  <gbt-lit-card color="#b8892b"><strong>Thank you for your support</strong></gbt-lit-card>
  <div role="radiogroup" aria-label="Plans" style="display:flex;gap:10px">
    <gbt-plan-card group="plan" name="Monthly" price="4.99 €" period="per month" [chosen]="true" />
    <gbt-plan-card group="plan" name="For life" price="199.99 €" period="once" />
  </div>
  <div role="list" aria-label="Path">
    <gbt-path-step title="First day" detail="A mark" state="reached"><gbt-icon drawing name="star" /></gbt-path-step>
    <gbt-path-step title="1 month" detail="A gold star" state="here"><gbt-icon drawing name="star" /></gbt-path-step>
    <gbt-path-step title="1 year" detail="A crown"><gbt-icon drawing name="star" /></gbt-path-step>
  </div>
</div>
```

## Accessibility

Put the plans in a `radiogroup`, the steps in a `list`.
