import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { DayDisc } from './day-disc'

const meta: Meta<DayDisc> = {
  title: 'Atoms/DayDisc',
  component: DayDisc,
}

export default meta
type Story = StoryObj<DayDisc>

const defaultTemplate = `<div style="display:flex;gap:.25rem">
        <gbt-day-disc label="Sunday 30 November" [number]="30" [outside]="true" />
        <gbt-day-disc label="Monday 1 December" [number]="1" />
        <gbt-day-disc label="Tuesday 2 December" [number]="2" [today]="true" />
        <gbt-day-disc label="Wednesday 3 December" [number]="3" [chosen]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [DayDisc] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
