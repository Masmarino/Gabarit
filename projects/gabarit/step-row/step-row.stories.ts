import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { StepRow } from './step-row'

const meta: Meta<StepRow> = {
  title: 'Molecules/StepRow',
  component: StepRow,
}

export default meta
type Story = StoryObj<StepRow>

const defaultTemplate = `<div role="list" aria-label="Steps" style="display:grid;gap:12px;width:300px">
        <gbt-step-row [number]="1" title="Open the app" detail="On your phone" />
        <gbt-step-row [number]="2" title="Scan the code" />
        <gbt-step-row state="done" stateLabel="done" title="Download" />
        <gbt-step-row state="running" stateLabel="under way" title="Install" />
        <gbt-step-row state="waiting" stateLabel="to come" title="Start" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [StepRow] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
