import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ColorSwatch } from './color-swatch'

const meta: Meta<ColorSwatch> = {
  title: 'Atoms/ColorSwatch',
  component: ColorSwatch,
}

export default meta
type Story = StoryObj<ColorSwatch>

const defaultTemplate = `<div style="display:flex;gap:.5rem;align-items:center">
        <gbt-color-swatch label="No colour" />
        <gbt-color-swatch label="Rust" color="#c2502d" [selected]="true" />
        <gbt-color-swatch label="Green" color="#2f7d5b" />
        <gbt-color-swatch label="Indigo" color="#4c5bd4" size="28" [tight]="true" [check]="true" [selected]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ColorSwatch] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
