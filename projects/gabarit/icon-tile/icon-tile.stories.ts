import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { IconTile } from './icon-tile'

const meta: Meta<IconTile> = {
  title: 'Atoms/IconTile',
  component: IconTile,
}

export default meta
type Story = StoryObj<IconTile>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <gbt-icon-tile icon="file" />
        <gbt-icon-tile icon="calendar" [radius]="8" tint="var(--color-success-text)" />
        <gbt-icon-tile text="1" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [IconTile] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
