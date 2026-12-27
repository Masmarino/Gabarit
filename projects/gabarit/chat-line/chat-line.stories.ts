import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ChatLine } from './chat-line'

const meta: Meta<ChatLine> = {
  title: 'Molecules/ChatLine',
  component: ChatLine,
}

export default meta
type Story = StoryObj<ChatLine>

const defaultTemplate = `<div style="display:grid;gap:8px;width:380px">
        <gbt-chat-line side="asked">What do I have tomorrow?</gbt-chat-line>
        <gbt-chat-line>Two appointments: the dentist at 9, the train at 17:12.</gbt-chat-line>
        <gbt-chat-line side="notice">Added to your notes</gbt-chat-line>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ChatLine] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
