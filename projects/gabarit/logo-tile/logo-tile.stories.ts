import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { LogoTile } from './logo-tile'

const meta: Meta<LogoTile> = {
  title: 'Atoms/LogoTile',
  component: LogoTile,
}

export default meta
type Story = StoryObj<LogoTile>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <gbt-logo-tile initials="A" color="#b0452a" />
        <gbt-logo-tile initials="RL" color="#2a6b4f" size="48" radius="14" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [LogoTile] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
