import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Dot } from './dot'

const meta: Meta<Dot> = {
  title: 'Atoms/Dot',
  component: Dot,
}

export default meta
type Story = StoryObj<Dot>

const defaultTemplate = `<div style="display:flex;gap:1rem;align-items:center">
        <gbt-dot />
        <gbt-dot color="var(--color-success-vivid-base)" glow="6" />
        <gbt-dot color="var(--color-error-vivid-base)" size="12" rim="2" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Dot] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
