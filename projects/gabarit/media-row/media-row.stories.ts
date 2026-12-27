import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { LibraryRow, MediaRow, TrackRow, QueueRow } from './media-row'

const meta: Meta<LibraryRow> = {
  title: 'Molecules/MediaRow',
  component: LibraryRow,
}

export default meta
type Story = StoryObj<LibraryRow>

const defaultTemplate = `<div style="display:grid;gap:4px;width:340px">
        <button gbtLibraryRow type="button" icon="music" title="Albums"></button>
        <button gbtMediaRow type="button" title="Night walk" subtitle="Lea Martin"><gbt-artwork [size]="48" tint="#7a4e9c" /></button>
        <button gbtTrackRow type="button" number="1" title="First light" subtitle="Lea Martin" duration="3:24"></button>
        <button gbtTrackRow type="button" number="2" title="Harbour" subtitle="Lea Martin" duration="4:02" playing></button>
        <button gbtTrackRow type="button" rank="1" title="Blue hour" subtitle="Paul Noir" duration="2:51"><gbt-artwork [size]="40" [radius]="4" tint="#2f6f8f" /></button>
        <div style="background:#2a2030;border-radius:12px;padding:8px">
          <button gbtQueueRow type="button" title="Harbour" subtitle="Lea Martin" current><gbt-artwork [size]="36" [radius]="4" tint="#7a4e9c" /></button>
          <button gbtQueueRow type="button" title="Blue hour" subtitle="Paul Noir"><gbt-artwork [size]="36" [radius]="4" tint="#2f6f8f" /></button>
        </div>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [LibraryRow, MediaRow, TrackRow, QueueRow, Artwork] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
