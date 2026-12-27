import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { DropLine } from './drop-line'

const meta: Meta<DropLine> = {
  title: 'Atoms/DropLine',
  component: DropLine,
}

export default meta
type Story = StoryObj<DropLine>

const defaultTemplate = `<div style="position:relative;padding:.75rem;width:240px">General<gbt-drop-line at="below" /></div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [DropLine] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
