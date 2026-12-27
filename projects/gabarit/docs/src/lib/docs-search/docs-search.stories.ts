import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../../../../.storybook/preview'
import { withDocs } from '../testing/docs-story-fixtures'
import { DocsSearch } from './docs-search'

const meta: Meta<DocsSearch> = {
  title: 'Molecules/DocsSearch',
  component: DocsSearch,
  decorators: [withDocs()],
}

export default meta
type Story = StoryObj<DocsSearch>

export const Default: Story = {}

export const Dark: Story = { decorators: [darkTheme] }
