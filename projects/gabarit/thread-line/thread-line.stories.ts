import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { TextLink } from '@masmarino/gabarit/text-link'
import { ThreadLine } from './thread-line'

const meta: Meta<ThreadLine> = {
  title: 'Molecules/ThreadLine',
  component: ThreadLine,
}

export default meta
type Story = StoryObj<ThreadLine>

const defaultTemplate = `<div style="display:grid;gap:8px;justify-items:center">
        <gbt-thread-line icon="phone" title="Audio call" detail="10:42 · 3 min" />
        <gbt-thread-line icon="phone" title="Missed call" detail="11:05" [failed]="true"><button gbtTextLink type="button" [strong]="true" [boxed]="true">Call back</button></gbt-thread-line>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ThreadLine, TextLink] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
