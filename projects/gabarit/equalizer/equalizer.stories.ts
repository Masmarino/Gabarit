import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Equalizer } from './equalizer'

const meta: Meta<Equalizer> = {
  title: 'Atoms/Equalizer',
  component: Equalizer,
}

export default meta
type Story = StoryObj<Equalizer>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-equalizer />
        <gbt-equalizer color="var(--color-success-vivid-base)" [paused]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Equalizer] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
