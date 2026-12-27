import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { StoryCard, StoryHead, StoryViews, StoryReply, StoryPerson } from './story-viewer'

const meta: Meta<StoryCard> = {
  title: 'Organisms/StoryViewer',
  component: StoryCard,
}

export default meta
type Story = StoryObj<StoryCard>

const defaultTemplate = `<div style="display:grid;gap:14px;width:320px">
        <div style="display:flex"><gbt-story-person name="You" label="You: your story" addLabel="Publish a story"><gbt-avatar name="Ada King" size="lg" /></gbt-story-person><gbt-story-person name="Marie" label="Marie: open their stories"><gbt-avatar name="Marie Curie" size="lg" /></gbt-story-person></div>
        <gbt-story-card label="Marie's story, 1 of 3" words="At the sea until Sunday" [count]="3" color="#2f5f7a" style="height:420px">
          <gbt-story-head head name="Marie" when="2 h ago"><gbt-avatar portrait name="Marie Curie" size="sm" /></gbt-story-head>
          <gbt-story-reply><input type="text" aria-label="Reply to Marie" placeholder="Reply…" /></gbt-story-reply>
        </gbt-story-card>
        <div style="background:#2f5f7a;padding:10px;border-radius:14px"><gbt-story-views label="Seen by" [people]="[{ name: 'Hugo', when: '2 h' }, { name: 'Camille', when: '3 h' }]" /></div>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [StoryCard, StoryHead, StoryViews, StoryReply, StoryPerson, Avatar],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
