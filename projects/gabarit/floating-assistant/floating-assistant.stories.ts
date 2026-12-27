import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Icon } from '@masmarino/gabarit/icon'
import { FloatingBubble, DropDisc, PointedPanel } from './floating-assistant'

const meta: Meta<FloatingBubble> = {
  title: 'Organisms/FloatingAssistant',
  component: FloatingBubble,
}

export default meta
type Story = StoryObj<FloatingBubble>

const defaultTemplate = `<div style="display:flex;gap:24px;align-items:center;padding:12px">
        <button gbtFloatingBubble type="button" aria-label="Open the assistant"><gbt-icon name="sparkles" /></button>
        <gbt-pointed-panel label="Assistant" style="width:220px"><p style="margin:14px">How can I help?</p></gbt-pointed-panel>
        <gbt-drop-disc />
        <gbt-drop-disc [near]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [FloatingBubble, DropDisc, PointedPanel, Icon] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
