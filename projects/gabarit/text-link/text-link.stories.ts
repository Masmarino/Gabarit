import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { TextLink } from './text-link'

const meta: Meta<TextLink> = {
  title: 'Atoms/TextLink',
  component: TextLink,
}

export default meta
type Story = StoryObj<TextLink>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <button gbtTextLink type="button">Retry</button>
        <button gbtTextLink type="button" icon="refresh-cw" [boxed]="true" [strong]="true">Refresh</button>
        <a gbtTextLink href="#help">Help</a>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [TextLink] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
