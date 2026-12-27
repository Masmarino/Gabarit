import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Disc } from './disc'

const meta: Meta<Disc> = {
  title: 'Atoms/Disc',
  component: Disc,
}

export default meta
type Story = StoryObj<Disc>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <gbt-disc color="var(--bg-track)" icon="lock" />
        <gbt-disc color="#c2502d" to="#4c5bd4" size="48" icon="sparkles" iconSize="22" ink="#fff" />
        <gbt-disc color="var(--color-success-vivid-base)" size="12" glow="8" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Disc] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
