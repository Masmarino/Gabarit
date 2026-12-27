import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Waveform } from './waveform'

const meta: Meta<Waveform> = {
  title: 'Atoms/Waveform',
  component: Waveform,
}

export default meta
type Story = StoryObj<Waveform>

const defaultTemplate = `<div style="display:grid;gap:1rem">
        <gbt-waveform [progress]="0.4" />
        <gbt-waveform [levels]="[0.1, 0.4, 0.9, 0.6, 0.3, 0.7, 1, 0.2]" count="8" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Waveform] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
