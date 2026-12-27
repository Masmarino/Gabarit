# HoverActions

The small buttons that come over a row or a card while the pointer is on it. The card carries the class `gbt-hover-group` and `position: relative`.

**Selector**: `gbt-hover-actions`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `raised` | `boolean` | `false` | Over the words of a row, which it hides: with a shadow. |

## Example

```html
<div class="gbt-hover-group" tabindex="0" role="group" aria-label="A note" style="position:relative;width:260px;padding:14px;border:1px solid var(--gbt-hairline);border-radius:10px">
  Put the pointer on this note
  <gbt-hover-actions><button gbtMediaButton type="button" icon="pin" aria-label="Pin" size="26" iconSize="13"></button><button gbtMediaButton type="button" icon="x" aria-label="Delete" size="26" iconSize="13"></button></gbt-hover-actions>
</div>
```

## Accessibility

Never removed from the page: the focus shows them too, and they are always there on a touch screen.
