# StageButton

What one presses on the dark ground of a call: a button, tabs, a pill among several, a switch.

## `button[gbtStageButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `tone` | `'neutral' \| 'go' \| 'stop'` | `'neutral'` | What it does: nothing special, joins, stops. |
| `stacked` | `boolean` | `false` | The icon above the label, half of its row. |
| `large` | `boolean` | `false` | The one action of a room. |

## `gbt-stage-tabs`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What they choose between, for a screen reader. |
| `tabs` | `readonly { id: string; label: string }[]` | `required` | The tabs. |
| `chosen (two-way)` | `string` | `required` | The chosen one. |

## `button[gbtStagePill]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `chosen` | `boolean` | `false` | The one that is shown. |

## `button[gbtStageSwitch]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `title` | `string` | `required` | What it does. |
| `detail` | `string` | `''` | Why. |
| `on (two-way)` | `boolean` | `false` | On or off. |

## Example

```html
<div style="display:grid;gap:14px;width:300px;padding:16px;background:#171513;border-radius:14px">
  <div style="display:flex;gap:8px"><button gbtStageButton type="button" icon="phone" tone="go">Join</button><button gbtStageButton type="button" icon="monitor" tone="stop">Stop</button><button gbtStageButton type="button" icon="monitor">Share</button></div>
  <gbt-stage-tabs label="What to share" [tabs]="[{ id: 'screens', label: 'Screens' }, { id: 'windows', label: 'Windows' }]" chosen="screens" />
  <div style="display:flex;gap:6px"><button gbtStagePill type="button" icon="monitor" chosen>Marie's screen</button><button gbtStagePill type="button" icon="users">Everyone</button></div>
  <button gbtStageSwitch type="button" icon="volume" title="Share the sound too" detail="What this computer plays" [on]="true"></button>
</div>
```

## Accessibility

Native buttons and choices; dark whatever the theme, so that faces and shared screens stand out.
