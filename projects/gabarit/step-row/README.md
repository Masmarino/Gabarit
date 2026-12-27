# StepRow

One step of several: its number and what to do, or how far it is.

**Selector**: `gbt-step-row`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What to do. |
| `detail` | `string` | `''` | How. |
| `number` | `number` | `1` | Its number, when it is to do. |
| `state` | `'todo' \| 'waiting' \| 'running' \| 'done' \| 'skipped'` | `'todo'` | To do by the person, or how far it is when it is being done. |
| `stateLabel` | `string` | `''` | The state in words, for a screen reader. |

## Example

```html
<div role="list" aria-label="Steps" style="display:grid;gap:12px;width:300px">
  <gbt-step-row [number]="1" title="Open the app" detail="On your phone" />
  <gbt-step-row [number]="2" title="Scan the code" />
  <gbt-step-row state="done" stateLabel="done" title="Download" />
  <gbt-step-row state="running" stateLabel="under way" title="Install" />
  <gbt-step-row state="waiting" stateLabel="to come" title="Start" />
</div>
```

## Accessibility

Put the steps in a `list`.
