import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { GifTile } from './gif-tile'

const meta: Meta<GifTile> = {
  title: 'Molecules/GifTile',
  component: GifTile,
}

export default meta
type Story = StoryObj<GifTile>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-gif-tile width="160" height="100" />
        <gbt-gif-tile width="160" height="100" missing="This GIF is no longer available" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [GifTile] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
