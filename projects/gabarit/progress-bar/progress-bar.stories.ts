import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ProgressBar } from './progress-bar'

const meta: Meta<ProgressBar> = {
  title: 'Atoms/ProgressBar',
  component: ProgressBar,
}

export default meta
type Story = StoryObj<ProgressBar>

const defaultTemplate = `<div style="display:grid;gap:1rem;width:240px">
        <gbt-progress-bar label="Download" [share]="0.4" />
        <gbt-progress-bar label="Storage" [share]="0.75" from="var(--color-success-vivid-base)" height="10" glow="6" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ProgressBar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
