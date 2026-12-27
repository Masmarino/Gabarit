# ImageCropper

A square to choose what one keeps of a picture: one drags it, zooms it with the wheel, and sees the circle it will be cut to.

**Selector**: `gbt-image-cropper`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `picture` | `string` | `required` | The address of the picture. |
| `shown` | `{ x: number; y: number; width: number; height: number }` | `required` | Where the whole picture stands in the frame, once zoomed: `x` and `y` are negative as soon as it goes past the corner. |
| `size` | `number` | `260` | The side of the frame, in pixels. |
| `label` | `string` | `required` | What one does there, for a screen reader: "Move with the arrows, zoom with plus and minus". |
| `(moved)` | `{ x: number; y: number }` |  | Dragged by so many pixels, or by an arrow. |
| `(zoomed)` | `number` |  | Zoomed by the wheel, plus or minus: what to multiply the zoom by. |

## Example

```html
<gbt-image-cropper picture="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 30'%3E%3Crect width='40' height='30' fill='%234b6d8c'/%3E%3Ccircle cx='28' cy='9' r='4' fill='%23f0c070'/%3E%3Cpath d='M0 30 14 12l9 11 5-6 12 13z' fill='%23263a4a'/%3E%3C/svg%3E" [shown]="{ x: -60, y: 0, width: 347, height: 260 }" label="Move with the arrows, zoom with plus and minus" />
```

## Accessibility

The arrows move it (faster with shift), plus and minus zoom it. The application keeps the zone; a slider beside it helps those who cannot turn a wheel.
