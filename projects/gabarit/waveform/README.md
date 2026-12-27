# Waveform

The bars of a sound: a voice message and how far it is played, a recording as it goes.

## `gbt-waveform`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `levels` | `readonly number[]` | `[]` | The sound's levels, from 0 to 1; none: a pattern. |
| `count` | `number` | `32` | How many bars. |
| `progress` | `number` | `0` | How far it is played, from 0 to 1. |
| `height` | `number` | `26` | Its height, in pixels. |
| `color` | `string \| null` | `null` | The bars played. |

## Example

```html
<div style="display:grid;gap:1rem">
  <gbt-waveform [progress]="0.4" />
  <gbt-waveform [levels]="[0.1, 0.4, 0.9, 0.6, 0.3, 0.7, 1, 0.2]" count="8" />
</div>
```

## Accessibility

Decorative: the button that plays it says the length and the state.
