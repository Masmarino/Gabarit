import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../../.storybook/preview'
import { ChartEmpty } from './chart-empty'

const meta: Meta<ChartEmpty> = {
  title: 'Organisms/ChartEmpty',
  component: ChartEmpty,
  args: { message: 'No request over this period.' },
}

export default meta
type Story = StoryObj<ChartEmpty>

export const Default: Story = {}

export const WithAction: Story = { args: { actionLabel: 'Widen the period' } }

export const Dark: Story = { args: { actionLabel: 'Widen the period' }, decorators: [darkTheme] }
