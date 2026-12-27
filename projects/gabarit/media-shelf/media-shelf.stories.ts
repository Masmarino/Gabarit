import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Button } from '@masmarino/gabarit/button'
import { MediaShelf, MediaCard, MediaHeader } from './media-shelf'

const meta: Meta<MediaShelf> = {
  title: 'Organisms/MediaShelf',
  component: MediaShelf,
}

export default meta
type Story = StoryObj<MediaShelf>

const defaultTemplate = `<div style="display:grid;gap:18px;width:420px">
        <gbt-media-header kind="Album" title="Night walk" subtitle="Lea Martin" glow="#7a4e9c"><gbt-artwork cover [size]="150" tint="#7a4e9c" /><gbt-button size="small" text="Play" /></gbt-media-header>
        <gbt-media-shelf label="Recently played">
          <button gbtMediaCard type="button" title="Night walk" subtitle="Lea Martin"><gbt-artwork tint="#7a4e9c" /></button>
          <button gbtMediaCard type="button" title="Blue hour, the complete recordings" subtitle="Paul Noir"><gbt-artwork tint="#2f6f8f" /></button>
          <button gbtMediaCard type="button" title="Harbour" subtitle="Nina Vale"><gbt-artwork tint="#8f5a2f" /></button>
        </gbt-media-shelf>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MediaShelf, MediaCard, MediaHeader, Artwork, Button] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
