import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Artwork } from '@masmarino/gabarit/artwork'
import { Cover, Plinth } from './cover'

const meta: Meta<Cover> = {
  title: 'Molecules/Cover',
  component: Cover,
}

export default meta
type Story = StoryObj<Cover>

const defaultTemplate = `<div style="width:320px">
        <gbt-cover color="linear-gradient(120deg, #4b6d8c, #7a4e9c)" raised />
        <gbt-plinth style="margin:-24px 0 0 14px;position:relative"><gbt-artwork [size]="48" [radius]="10" tint="#8f5a2f" /></gbt-plinth>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Cover, Plinth, Artwork] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
