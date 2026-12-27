import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Strip } from './strip'

const meta: Meta<Strip> = {
  title: 'Molecules/Strip',
  component: Strip,
}

export default meta
type Story = StoryObj<Strip>

const defaultTemplate = `<div style="width:320px">
        <gbt-strip style="padding:10px 14px">To: Marie, Hugo</gbt-strip>
        <gbt-strip line="above" style="padding:10px 14px;margin-top:40px">2 files, 3 MB</gbt-strip>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Strip] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
