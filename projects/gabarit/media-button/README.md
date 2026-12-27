# MediaButton

A button of a call, of a player, of what is shown on an image: an icon on a ground of its own colour.

**Selector**: `button[gbtMediaButton]`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `icon` | `string` | `required` | Its icon. |
| `aria-label` | `string` | `required` | Its name, for a screen reader and the tooltip. |
| `size` | `number` | `36` | Its diameter, in pixels. |
| `iconSize` | `number` | `15` | Its icon's size. |
| `radius` | `number \| null` | `null` | Its corners; a circle without. |
| `ground` | `string \| null` | `null` | Its ground; none without. |
| `ink` | `string \| null` | `null` | Its icon's colour. |
| `toggled` | `boolean \| null` | `null` | A switch: on or off, told to a screen reader. |

## Example

```html
<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#1d1a17">
  <button gbtMediaButton type="button" icon="mic" aria-label="Microphone" ground="#3a352f" ink="#fff" [toggled]="true"></button>
  <button gbtMediaButton type="button" icon="phone" aria-label="Hang up" ground="#c0392b" ink="#fff" size="44" iconSize="20"></button>
  <button gbtMediaButton type="button" icon="skip-forward" aria-label="Next" ink="#fff"></button>
</div>
```

## Accessibility

`aria-label` names it; a switch says whether it is on (`role="switch"`).
