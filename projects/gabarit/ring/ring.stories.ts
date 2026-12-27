import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Ring } from './ring'

const meta: Meta<Ring> = {
  title: 'Atoms/Ring',
  component: Ring,
}

export default meta
type Story = StoryObj<Ring>

const defaultTemplate = `<gbt-ring color="var(--accent)" gap="4">
        <span style="width:40px;height:40px;border-radius:50%;background:var(--bg-track)"></span>
      </gbt-ring>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Ring] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
