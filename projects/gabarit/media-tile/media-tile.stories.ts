import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { MediaTile } from './media-tile'

const meta: Meta<MediaTile> = {
  title: 'Molecules/MediaTile',
  component: MediaTile,
}

export default meta
type Story = StoryObj<MediaTile>

const defaultTemplate = `<div style="display:grid;gap:12px">
        <gbt-media-tile [width]="260" [height]="170" [shades]="['#c98f5a', '#5a3f6e']" label="A sunset" />
        <gbt-media-tile [width]="260" [height]="150" video caption="1:24" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MediaTile] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
