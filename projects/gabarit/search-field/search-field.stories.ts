import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { SearchField } from './search-field'

const meta: Meta<SearchField> = {
  title: 'Molecules/SearchField',
  component: SearchField,
}

export default meta
type Story = StoryObj<SearchField>

const defaultTemplate = `<div style="display:grid;gap:10px;width:300px">
        <gbt-search-field label="Search the messages" placeholder="Search" size="large" />
        <gbt-search-field label="Search the notes" value="holidays" />
        <gbt-search-field label="Add an item" placeholder="Add an item" icon="plus" size="small" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [SearchField] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
