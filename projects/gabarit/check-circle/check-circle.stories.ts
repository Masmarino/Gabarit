import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { CheckCircle } from './check-circle'

const meta: Meta<CheckCircle> = {
  title: 'Atoms/CheckCircle',
  component: CheckCircle,
}

export default meta
type Story = StoryObj<CheckCircle>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-check-circle label="Call the plumber" />
        <gbt-check-circle label="Buy bread" [checked]="true" />
        <gbt-check-circle label="Water the plants" size="28" tint="var(--accent)" [checked]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [CheckCircle] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
