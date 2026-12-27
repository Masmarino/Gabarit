# StoryCard

A story full of the page: a card, a line per story, a click on each side to go back or on; who has seen it, the answer, and the row of people who have one.

## `gbt-story-card`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it is, for a screen reader: "Marie's story, 1 of 3". |
| `color` | `string` | `'#5a4a6e'` | Its ground without a picture. |
| `picture` | `string \| null` | `null` | The address of its picture. |
| `pictureLabel` | `string` | `''` | What the picture shows. |
| `words` | `string` | `''` | In the middle, on a ground of their own over a picture. |
| `count` | `number` | `1` | How many stories. |
| `at` | `number` | `0` | Which one, from 0. |
| `backLabel` | `string` | `'Previous story'` | The name of its left third. |
| `nextLabel` | `string` | `'Next story'` | The name of the rest. |
| `(back)` | `void` |  | One goes back. |
| `(next)` | `void` |  | One goes on. |

## `gbt-story-head`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Whose it is. |
| `when` | `string` | `''` | Since when. |

## `gbt-story-views`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `label` | `string` | `required` | What it lists, for a screen reader. |
| `people` | `readonly { name: string; when: string; picture?: string }[]` | `[]` | Who has seen it. |
| `empty` | `string` | `''` | Said when nobody has. |

## `gbt-story-reply`

## `gbt-story-person`

| Input | Type | Default | Role |
| --- | --- | --- | --- |
| `name` | `string` | `required` | Under their photo. |
| `label` | `string` | `''` | What a click does; it holds the name. |
| `addLabel` | `string` | `''` | One's own: the name of its "+", that publishes. |
| `(opened)` | `void` |  | One opens their stories. |
| `(add)` | `void` |  | One publishes. |

## Example

```html
<div style="display:grid;gap:14px;width:320px">
  <div style="display:flex"><gbt-story-person name="You" label="You: your story" addLabel="Publish a story"><gbt-avatar name="Ada King" size="lg" /></gbt-story-person><gbt-story-person name="Marie" label="Marie: open their stories"><gbt-avatar name="Marie Curie" size="lg" /></gbt-story-person></div>
  <gbt-story-card label="Marie's story, 1 of 3" words="At the sea until Sunday" [count]="3" color="#2f5f7a" style="height:420px">
    <gbt-story-head head name="Marie" when="2 h ago"><gbt-avatar portrait name="Marie Curie" size="sm" /></gbt-story-head>
    <gbt-story-reply><input type="text" aria-label="Reply to Marie" placeholder="Reply…" /></gbt-story-reply>
  </gbt-story-card>
  <div style="background:#2f5f7a;padding:10px;border-radius:14px"><gbt-story-views label="Seen by" [people]="[{ name: 'Hugo', when: '2 h' }, { name: 'Camille', when: '3 h' }]" /></div>
</div>
```

## Accessibility

Open it in a dialog of your own; its two sides are buttons, so the keyboard goes through the stories too.
