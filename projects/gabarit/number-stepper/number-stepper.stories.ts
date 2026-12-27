import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { NumberStepper } from './number-stepper'

const meta: Meta<NumberStepper> = {
  title: 'Atoms/NumberStepper',
  component: NumberStepper,
}

export default meta
type Story = StoryObj<NumberStepper>

const defaultTemplate = `<div style="width:280px">
        <gbt-number-stepper label="People" [value]="4" min="2" max="12" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [NumberStepper] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
