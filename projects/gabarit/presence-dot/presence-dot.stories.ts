import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { PresenceDot } from './presence-dot'

const meta: Meta<PresenceDot> = {
  title: 'Atoms/PresenceDot',
  component: PresenceDot,
}

export default meta
type Story = StoryObj<PresenceDot>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-presence-dot presence="online" label="Online" size="18" />
        <gbt-presence-dot presence="away" label="Away" size="18" />
        <gbt-presence-dot presence="busy" label="Busy" size="18" />
        <gbt-presence-dot presence="offline" label="Offline" size="18" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [PresenceDot] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
