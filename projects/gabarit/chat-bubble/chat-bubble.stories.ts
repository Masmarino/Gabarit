import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ChatBubble, BubbleItem, VoiceNote, LinkPreview } from './chat-bubble'

const meta: Meta<ChatBubble> = {
  title: 'Molecules/ChatBubble',
  component: ChatBubble,
}

export default meta
type Story = StoryObj<ChatBubble>

const defaultTemplate = `<div style="display:flex;flex-direction:column;gap:3px;width:360px">
        <gbt-chat-bubble>There is a room left, will you join us?</gbt-chat-bubble>
        <gbt-chat-bubble [last]="true"><gbt-voice-note time="0:12" [progress]="0.4" /></gbt-chat-bubble>
        <gbt-chat-bubble side="mine" style="align-self:end">I arrive by train at 9:12</gbt-chat-bubble>
        <gbt-chat-bubble side="mine" color="#2a6b4f" [last]="true" style="align-self:end"><gbt-bubble-item title="Tickets.pdf" detail="120 KB" /></gbt-chat-bubble>
        <gbt-chat-bubble side="named">@Marie, are you there?</gbt-chat-bubble>
        <gbt-chat-bubble><gbt-link-preview title="The refuge" summary="Open all winter." site="refuge.example" /></gbt-chat-bubble>
        <gbt-chat-bubble [faded]="true" [last]="true">Message deleted</gbt-chat-bubble>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ChatBubble, BubbleItem, VoiceNote, LinkPreview] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
