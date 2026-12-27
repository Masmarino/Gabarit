import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { DragPreview } from './drag-preview'

const meta: Meta<DragPreview> = {
  title: 'Molecules/DragPreview',
  component: DragPreview,
}

export default meta
type Story = StoryObj<DragPreview>

const defaultTemplate = `<div style="display:flex;gap:12px"><gbt-drag-preview icon="mail">3 mails</gbt-drag-preview><gbt-drag-preview icon="folder" tint="#7a4e9c">Friends</gbt-drag-preview></div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [DragPreview] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
