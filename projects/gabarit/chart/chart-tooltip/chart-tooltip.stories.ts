import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../../.storybook/preview'
import { ChartAxis } from '../chart-axis/chart-axis'
import { ChartFrame } from '../chart-frame/chart-frame'
import { ChartTooltip } from './chart-tooltip'

const HOURS = [0, 1, 2, 3, 4]

const meta: Meta<ChartTooltip<number>> = {
  title: 'Organisms/ChartTooltip',
  component: ChartTooltip,
  parameters: {
    docs: {
      description: { component: 'Point at the chart, or move along it with the arrow keys.' },
    },
  },
  render: () => ({
    props: {
      hours: HOURS,
      x: { kind: 'linear', domain: [0, 4] },
      y: { kind: 'linear', domain: [0, 100] },
      points: HOURS.map((hour) => ({
        x: hour,
        header: `${hour}:00`,
        rows: [
          { label: 'Requests', value: String(20 * hour), series: 1, pattern: 'solid' },
          { label: 'Errors', value: String(hour), series: 2, pattern: 'dashed' },
        ],
      })),
    },
    template: `
      <gbt-chart-frame label="Requests per hour" [x]="x" [y]="y" [pointValues]="hours" [size]="{ width: 720, height: 300 }">
        <svg:g gbtChartLayer>
          <svg:g gbtChartAxis axis="x"></svg:g>
          <svg:g gbtChartAxis axis="y"></svg:g>
        </svg:g>
        <gbt-chart-tooltip [points]="points" />
      </gbt-chart-frame>
    `,
    moduleMetadata: { imports: [ChartFrame, ChartAxis, ChartTooltip] },
  }),
}

export default meta
type Story = StoryObj<ChartTooltip<number>>

export const Default: Story = {}

export const Dark: Story = { decorators: [darkTheme] }
