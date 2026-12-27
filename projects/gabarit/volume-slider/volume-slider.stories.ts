import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { VolumeSlider } from './volume-slider'

const meta: Meta<VolumeSlider> = {
  title: 'Atoms/VolumeSlider',
  component: VolumeSlider,
}

export default meta
type Story = StoryObj<VolumeSlider>

const defaultTemplate = `<div style="width:220px;padding:1rem;background:#1d1a17">
        <gbt-volume-slider label="Volume" [level]="0.6" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [VolumeSlider] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
