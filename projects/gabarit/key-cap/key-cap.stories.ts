import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { KeyCap } from './key-cap'

const meta: Meta<KeyCap> = {
  title: 'Atoms/KeyCap',
  component: KeyCap,
}

export default meta
type Story = StoryObj<KeyCap>

const defaultTemplate = `<p>Open the search: <gbt-key-cap>⌘ K</gbt-key-cap></p>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [KeyCap] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
