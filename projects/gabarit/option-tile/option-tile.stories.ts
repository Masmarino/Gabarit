import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Disc } from '@masmarino/gabarit/disc'
import { OptionTile } from './option-tile'

const meta: Meta<OptionTile> = {
  title: 'Molecules/OptionTile',
  component: OptionTile,
}

export default meta
type Story = StoryObj<OptionTile>

const defaultTemplate = `<div role="radiogroup" aria-label="Look" style="display:flex;flex-wrap:wrap;gap:8px;align-items:center;width:400px">
        <gbt-option-tile name="look" label="Sea" [chosen]="true"><gbt-artwork [size]="64" label="" /></gbt-option-tile>
        <gbt-option-tile name="look" label="Gold" locked="With the subscription"><gbt-artwork [size]="64" label="" /></gbt-option-tile>
        <gbt-option-tile name="look" look="disc" label="Red" [chosen]="true"><gbt-disc size="28" color="#a63d2f" /></gbt-option-tile>
        <gbt-option-tile name="look" look="disc" label="Green"><gbt-disc size="28" color="#2a6b4f" /></gbt-option-tile>
        <gbt-option-tile name="look" look="pill" label="Mono" [chosen]="true" />
        <gbt-option-tile name="look" look="row" label="Always" [chosen]="true" style="width:100%" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [OptionTile, Artwork, Disc] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
