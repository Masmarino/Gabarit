import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { CheckCircle } from '@masmarino/gabarit/check-circle'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { CardRow } from './card-row'

const meta: Meta<CardRow> = {
  title: 'Molecules/CardRow',
  component: CardRow,
}

export default meta
type Story = StoryObj<CardRow>

const defaultTemplate = `<div style="display:grid;gap:8px;width:380px">
        <gbt-card-row title="Call the plumber" note="Kitchen"><gbt-check-circle leading label="Call the plumber" /><span details>Today · 14:00</span><button actions gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button></gbt-card-row>
        <gbt-card-row title="Water the plants" [done]="true"><gbt-check-circle leading label="Water the plants" [checked]="true" /></gbt-card-row>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [CardRow, CheckCircle, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
