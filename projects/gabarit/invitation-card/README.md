# InvitationCard

An invitation to an event: what, when, where, who; the answers.

**Selector**: `gbt-invitation-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | What it is. |
| `lines` | `readonly string[]` | `[]` | When, where. |
| `note` | `string` | `''` | From whom. |
| `status` | `string` | `''` | What has been answered, or that it is cancelled. |
| `cancelled` | `boolean` | `false` | Its title struck, its status in red. |

## Example

```html
<div style="display:grid;gap:12px;width:340px">
  <gbt-invitation-card title="Team lunch" [lines]="['Friday, 12:30', 'Café des Arts']" note="From Camille"><gbt-button size="small" text="Accept" /><gbt-button size="small" variant="secondary" text="Decline" /></gbt-invitation-card>
  <gbt-invitation-card title="Meeting" [lines]="['Monday, 9:00']" status="Cancelled" [cancelled]="true" />
</div>
```
