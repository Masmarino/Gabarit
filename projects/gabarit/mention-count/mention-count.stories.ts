import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { MentionCount } from './mention-count'

const meta: Meta<MentionCount> = {
  title: 'Atoms/MentionCount',
  component: MentionCount,
}

export default meta
type Story = StoryObj<MentionCount>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-mention-count [count]="4" />
        <gbt-mention-count [count]="120" />
        <gbt-mention-count [count]="12" [accent]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MentionCount] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
