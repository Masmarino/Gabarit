import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { ChatBubble } from '@masmarino/gabarit/chat-bubble'
import { ReactionCluster, ReactionBar, ReactionRow } from './reactions'

const meta: Meta<ReactionCluster> = {
  title: 'Organisms/Reactions',
  component: ReactionCluster,
}

export default meta
type Story = StoryObj<ReactionCluster>

const defaultTemplate = `<div style="display:grid;gap:36px;width:360px;padding-top:20px">
        <gbt-chat-bubble style="position:relative">The sunrise this morning<button gbtReactions type="button" aria-label="Reactions: heart, laugh" [reactions]="[{ emoji: '😍', mine: true }, { emoji: '😂' }]"></button></gbt-chat-bubble>
        <gbt-chat-bubble side="mine" style="position:relative;justify-self:end">I arrive at 9:12<button gbtReactions type="button" aria-label="Reactions: pig" [mine]="true" [reactions]="[{ emoji: '🐷' }]"></button></gbt-chat-bubble>
        <gbt-reaction-bar chosen="👍" [emojis]="[{ emoji: '❤️', label: 'Heart' }, { emoji: '👍', label: 'Thumb up' }, { emoji: '😂', label: 'Laugh' }]" />
        <gbt-reaction-row name="Marie" detail="10:42" emoji="😍" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ReactionCluster, ReactionBar, ReactionRow, ChatBubble] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
