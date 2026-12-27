import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { DateTile } from './date-tile'

const meta: Meta<DateTile> = {
  title: 'Atoms/DateTile',
  component: DateTile,
}

export default meta
type Story = StoryObj<DateTile>

const defaultTemplate = `<div style="display:flex;gap:1rem">
        <gbt-date-tile day="FRI." number="14" />
        <gbt-date-tile day="SAT." number="15" tint="var(--color-success-text)" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [DateTile] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
