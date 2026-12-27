import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { GroupLabel } from './group-label'

const meta: Meta<GroupLabel> = {
  title: 'Atoms/GroupLabel',
  component: GroupLabel,
}

export default meta
type Story = StoryObj<GroupLabel>

const defaultTemplate = `<gbt-group-label id="members">Members</gbt-group-label>
      <ul aria-labelledby="members"><li>Marie</li></ul>
      <gbt-group-label [quiet]="true">Offline</gbt-group-label>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [GroupLabel] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
