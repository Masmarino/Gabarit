import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ProgressRing } from './progress-ring'

const meta: Meta<ProgressRing> = {
  title: 'Atoms/ProgressRing',
  component: ProgressRing,
}

export default meta
type Story = StoryObj<ProgressRing>

const defaultTemplate = `<div style="display:flex;gap:2rem;align-items:center">
        <gbt-progress-ring label="Download" [share]="0.3" />
        <gbt-progress-ring label="Timer" [share]="0.6" size="120" thickness="8">12:30</gbt-progress-ring>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ProgressRing] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
