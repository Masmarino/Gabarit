# LongList

A long list of rows of any height: only those in view are drawn, and a conversation stays at its end.

**Selector**: `gbt-long-list`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it lists, for a screen reader. |
| `fromEnd` | `boolean` | `false` | It starts at its end and follows what arrives: a conversation. |
| `rowHeight` | `number` | `56` | The usual height of a row, in pixels, for those that are not drawn yet. |

## Example

```html
<gbt-long-list label="Conversation" fromEnd style="height:160px;width:280px">
  <p>Are you there?</p><p>Yes!</p><p>We leave at eight.</p><p>I bring the bread.</p><p>And the cheese?</p><p>The last message, in view.</p>
</gbt-long-list>
```

## Accessibility

The rows stay in the page, so that a screen reader and the search of the browser find them all.
