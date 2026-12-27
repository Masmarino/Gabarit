# TranscriptEntry

What was said in a session with a coding assistant: long texts one reads rather than a chat.

**Selector**: `gbt-transcript-entry`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `who` | `string` | `required` | Who speaks. |
| `mine` | `boolean` | `false` | Mine: on the right, washed with the accent. |

## Example

```html
<div style="display:grid;gap:8px;width:420px">
  <gbt-transcript-entry who="You" [mine]="true">Run the tests again.</gbt-transcript-entry>
  <gbt-transcript-entry who="Assistant">All the tests pass.</gbt-transcript-entry>
</div>
```
