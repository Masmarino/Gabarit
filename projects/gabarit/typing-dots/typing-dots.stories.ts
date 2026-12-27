import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { TypingDots } from './typing-dots'

const meta: Meta<TypingDots> = {
  title: 'Atoms/TypingDots',
  component: TypingDots,
}

export default meta
type Story = StoryObj<TypingDots>

const defaultTemplate = `<div style="display:flex;gap:2rem">
        <gbt-typing-dots label="Marie is typing" />
        <gbt-typing-dots label="Sam is typing" [bubble]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [TypingDots] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
