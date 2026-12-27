import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { Notice } from './notice'

const meta: Meta<Notice> = {
  title: 'Molecules/Notice',
  component: Notice,
}

export default meta
type Story = StoryObj<Notice>

const defaultTemplate = `<div style="display:grid;gap:10px;width:340px">
        <gbt-notice icon="info">This session is open elsewhere.</gbt-notice>
        <gbt-notice tone="warning" icon="alert-triangle">The connection is slow.<gbt-button action size="small" variant="secondary" text="Try again" /></gbt-notice>
        <gbt-notice tone="error" icon="alert-circle" bare>The photo was not sent.</gbt-notice>
        <gbt-notice tone="success" icon="check-circle" small>Saved</gbt-notice>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Notice, Button] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
