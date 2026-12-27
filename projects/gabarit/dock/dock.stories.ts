import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { MentionCount } from '@masmarino/gabarit/mention-count'
import { Dock, DockTile, DockButton, DockSeparator } from './dock'

const meta: Meta<Dock> = {
  title: 'Organisms/Dock',
  component: Dock,
}

export default meta
type Story = StoryObj<Dock>

const defaultTemplate = `<gbt-dock label="Communities">
        <button gbtDockTile type="button" aria-label="Marmots" [current]="true"><gbt-artwork [size]="30" [radius]="10" label="" /></button>
        <button gbtDockTile type="button" aria-label="Readers, 2 mentions" [news]="true"><gbt-artwork [size]="30" [radius]="10" label="" /><gbt-mention-count corner [count]="2" /></button>
        <button gbtDockTile type="button" aria-label="Cooks" drop="into"><gbt-artwork [size]="30" [radius]="10" label="" /></button>
        <gbt-dock-separator />
        <button gbtDockButton type="button" icon="plus" aria-label="Join a community"></button>
      </gbt-dock>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Dock, DockTile, DockButton, DockSeparator, Artwork, MentionCount] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
