import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { TranscriptEntry } from './transcript'

const meta: Meta<TranscriptEntry> = {
  title: 'Molecules/Transcript',
  component: TranscriptEntry,
}

export default meta
type Story = StoryObj<TranscriptEntry>

const defaultTemplate = `<div style="display:grid;gap:8px;width:420px">
        <gbt-transcript-entry who="You" [mine]="true">Run the tests again.</gbt-transcript-entry>
        <gbt-transcript-entry who="Assistant">All the tests pass.</gbt-transcript-entry>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [TranscriptEntry] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
