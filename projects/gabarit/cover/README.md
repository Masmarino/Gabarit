# Cover

The picture at the top of something: a banner, and the ground that parts from it what overlaps it.

## `gbt-cover`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `picture` | `string \| null` | `null` | The address of the banner. |
| `color` | `string \| null` | `null` | Its ground without a picture. |
| `height` | `number` | `90` | Its height, in pixels. |
| `radius` | `number` | `12` | Its corners, in pixels. |
| `raised` | `boolean` | `false` | Its foot darkens a little for what overlaps it, and it casts a shadow. |
| `top` | `boolean` | `false` | Only its two top corners are round: it goes on into what follows. |

## `gbt-plinth`

## Example

```html
<div style="width:320px">
  <gbt-cover color="linear-gradient(120deg, #4b6d8c, #7a4e9c)" raised />
  <gbt-plinth style="margin:-24px 0 0 14px;position:relative"><gbt-artwork [size]="48" [radius]="10" tint="#8f5a2f" /></gbt-plinth>
</div>
```

## Accessibility

The banner is a decoration: what it shows is said elsewhere.
