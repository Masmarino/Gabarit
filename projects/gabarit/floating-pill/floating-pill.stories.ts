import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { FloatingPill, BarPill, BackButton } from './floating-pill'

const meta: Meta<FloatingPill> = {
  title: 'Molecules/FloatingPill',
  component: FloatingPill,
}

export default meta
type Story = StoryObj<FloatingPill>

const defaultTemplate = `<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
        <button gbtFloatingPill type="button">New messages</button>
        <button gbtBarPill type="button" icon="download">Update</button>
        <button gbtBarPill type="button" icon="phone" color="#1f6b45" [large]="true">Join</button>
        <button gbtBackButton type="button">Music</button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [FloatingPill, BarPill, BackButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
