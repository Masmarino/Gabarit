import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Artwork } from './artwork'

const meta: Meta<Artwork> = {
  title: 'Atoms/Artwork',
  component: Artwork,
}

export default meta
type Story = StoryObj<Artwork>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <gbt-artwork size="96" />
        <gbt-artwork size="96" tint="#a3452c" />
        <gbt-artwork size="96" tint="#2d6f8f" [round]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Artwork] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
