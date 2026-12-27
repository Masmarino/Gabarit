import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { FileTile, FileCard, FileChip } from './file-tile'

const meta: Meta<FileTile> = {
  title: 'Molecules/FileTile',
  component: FileTile,
}

export default meta
type Story = StoryObj<FileTile>

const defaultTemplate = `<div style="display:grid;gap:10px;width:340px;justify-items:start">
        <gbt-file-tile name="Quote.pdf" detail="120 KB" style="justify-self:stretch"><button gbtMediaButton type="button" icon="download" aria-label="Save Quote.pdf"></button></gbt-file-tile>
        <button gbtFileCard type="button" aria-label="Open the file, 2 MB" name="A very long name of a file for a small card.pdf" detail="2 MB"></button>
        <gbt-file-chip name="Quote.pdf" detail="120 KB" />
        <gbt-file-chip name="Video.mov" detail="2 GB" [dropped]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [FileTile, FileCard, FileChip, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
