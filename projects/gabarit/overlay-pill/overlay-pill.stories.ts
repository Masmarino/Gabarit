import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { OverlayPill } from './overlay-pill'

const meta: Meta<OverlayPill> = {
  title: 'Atoms/OverlayPill',
  component: OverlayPill,
}

export default meta
type Story = StoryObj<OverlayPill>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#5a6b7a">
        <gbt-overlay-pill label="Marie" icon="mic-off" iconColor="#ff9c8a" />
        <gbt-overlay-pill label="Sam" size="compact" />
        <gbt-overlay-pill label="Shared screen" icon="monitor" size="bar" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [OverlayPill] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
