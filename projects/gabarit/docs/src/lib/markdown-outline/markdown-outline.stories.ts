import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../../../../.storybook/preview'
import { withDocs } from '../testing/docs-story-fixtures'
import { MarkdownOutline } from './markdown-outline'

const meta: Meta<MarkdownOutline> = {
  title: 'Molecules/MarkdownOutline',
  component: MarkdownOutline,
  decorators: [withDocs()],
  args: {
    entries: [
      { level: 2, text: 'Installation', id: 'installation' },
      { level: 3, text: 'Linux', id: 'linux' },
      { level: 4, text: 'Variables', id: 'variables' },
      { level: 2, text: 'Usage', id: 'usage' },
    ],
  },
}

export default meta
type Story = StoryObj<MarkdownOutline>

export const Default: Story = {}

export const Dark: Story = { decorators: [darkTheme] }
