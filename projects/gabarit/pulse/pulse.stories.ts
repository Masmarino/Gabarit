import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { SpeakingRing, PulseRings } from './pulse'

const meta: Meta<SpeakingRing> = {
  title: 'Atoms/Pulse',
  component: SpeakingRing,
}

export default meta
type Story = StoryObj<SpeakingRing>

const defaultTemplate = `<div style="display:flex;gap:4rem;padding:2rem">
        <span style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"><gbt-speaking-ring /></span>
        <span style="position:relative;width:56px;height:56px;border-radius:50%;background:var(--bg-track)"><gbt-pulse-rings /></span>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [SpeakingRing, PulseRings] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
