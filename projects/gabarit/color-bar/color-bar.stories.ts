import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ColorBar } from './color-bar'

const meta: Meta<ColorBar> = {
  title: 'Atoms/ColorBar',
  component: ColorBar,
}

export default meta
type Story = StoryObj<ColorBar>

const defaultTemplate = `<div style="display:flex;gap:1rem;height:40px">
        <gbt-color-bar />
        <gbt-color-bar color="var(--color-success-vivid-base)" />
        <gbt-color-bar color="var(--color-error-vivid-base)" glow="8" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ColorBar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
