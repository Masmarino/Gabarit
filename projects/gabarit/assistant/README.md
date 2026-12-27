# AssistantHeader

The assistant's panel: its header, what it offers, where one writes to it, who it is before it is turned on, its installation.

## `gbt-assistant-header`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Its name. |
| `status` | `string` | `''` | What it is doing. |

## `gbt-assistant-composer`

## `gbt-assistant-offer`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | "What can I do for you?" |
| `detail` | `string` | `''` | What about. |

## `gbt-assistant-welcome`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Who it is. |
| `message` | `string` | `''` | In a few words. |
| `note` | `string` | `''` | Under its buttons. |

## `gbt-install-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `title` | `string` | `required` | Where it is. |
| `message` | `string` | `''` | What is going on. |
| `note` | `string` | `''` | How much is left. |

## Example

```html
<div style="display:grid;gap:14px;width:360px">
  <gbt-assistant-header name="Nova" status="Thinking…"><gbt-icon portrait name="sparkles" /><button gbtMediaButton type="button" icon="x" aria-label="Close"></button></gbt-assistant-header>
  <gbt-assistant-offer title="What can I do for you?" detail="In this conversation">
    <button gbtIdea type="button" look="row">Sum up what I missed</button>
    <button gbtIdea type="button" look="row" icon="calendar">Find an evening for everyone</button>
  </gbt-assistant-offer>
  <gbt-install-card title="Nova is on her way" message="You can close this window." note="1.2 GB of 2 GB"><gbt-progress-bar progress label="Download" [share]="0.6" /><gbt-button size="small" variant="secondary" text="Pause" /></gbt-install-card>
  <gbt-assistant-composer><input type="text" placeholder="Ask Nova" aria-label="Ask Nova" /><button after gbtMediaButton type="button" icon="arrow-up" aria-label="Send"></button></gbt-assistant-composer>
  <gbt-assistant-welcome title="Meet Nova" message="She helps you on this device, and tells no one." note="You can turn her off at any time."><gbt-button text="Turn on" /></gbt-assistant-welcome>
</div>
```

## Accessibility

Who it is (its portrait, its name) comes from the application.
