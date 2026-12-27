import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { CodeGrid } from './code-grid'

const meta: Meta<CodeGrid> = {
  title: 'Molecules/CodeGrid',
  component: CodeGrid,
}

export default meta
type Story = StoryObj<CodeGrid>

const defaultTemplate = `<div style="display:grid;gap:1rem;width:380px">
        <gbt-code-grid label="Recovery words" [numbered]="true" [items]="['anchor', 'bridge', 'candle', 'desert', 'engine', 'forest']" />
        <gbt-code-grid label="Safety number" [items]="['48213', '90417', '22860', '71935']" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [CodeGrid] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
