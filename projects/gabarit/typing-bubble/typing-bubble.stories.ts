import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { TypingBubble } from './typing-bubble'

const meta: Meta<TypingBubble> = {
  title: 'Molecules/TypingBubble',
  component: TypingBubble,
}

export default meta
type Story = StoryObj<TypingBubble>

const defaultTemplate = `<gbt-typing-bubble label="Camille is typing" />`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [TypingBubble] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
