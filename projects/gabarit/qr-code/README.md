# QrCode

A QR code, drawn from its modules, black on white with its margin (a phone reads it in dark mode too).

**Selector**: `gbt-qr-code`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `modules` | `readonly boolean[]` | `required` | The modules, line after line (`true`: dark). The application computes them. |
| `width` | `number` | `required` | How many modules in a line. |
| `label` | `string` | `required` | What the code opens, for a screen reader. |
| `size` | `number` | `200` | Its side, in pixels. |
| `radius` | `number` | `0` | Its white ground's corners. |

## Example

```html
<gbt-qr-code label="Add Marie" [width]="3" [modules]="[true, false, true, false, true, false, true, true, false]" size="160" radius="12" />
```

## Accessibility

An image named by `label`; offer the same thing as a link or a code to type beside it.
