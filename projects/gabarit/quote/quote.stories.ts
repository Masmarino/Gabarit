import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { ChatBubble } from '@masmarino/gabarit/chat-bubble'
import { Quote } from './quote'

const meta: Meta<Quote> = {
  title: 'Molecules/Quote',
  component: Quote,
}

export default meta
type Story = StoryObj<Quote>

const defaultTemplate = `<div style="display:grid;gap:8px;width:300px">
        <gbt-chat-bubble><button gbtQuote type="button" author="Camille">See you there at noon, in front of the station</button> I will be there.</gbt-chat-bubble>
        <gbt-chat-bubble side="mine"><gbt-quote author="Camille">See you there</gbt-quote> So will I.</gbt-chat-bubble>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Quote, ChatBubble] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
