import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../../../../.storybook/preview'
import { DOCS_INDEX } from '../testing/docs-fixtures'
import { withDocs } from '../testing/docs-story-fixtures'
import { DocsNav } from './docs-nav'

const meta: Meta<DocsNav> = {
  title: 'Organisms/DocsNav',
  component: DocsNav,
  decorators: [withDocs()],
  args: { index: DOCS_INDEX, section: 'ci-cd', page: 'reference-yaml' },
}

export default meta
type Story = StoryObj<DocsNav>

export const Default: Story = {}

export const Dark: Story = { decorators: [darkTheme] }
