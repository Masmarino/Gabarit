import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { SidebarRow } from './sidebar-row'

const meta: Meta<SidebarRow> = {
  title: 'Molecules/SidebarRow',
  component: SidebarRow,
}

export default meta
type Story = StoryObj<SidebarRow>

const defaultTemplate = `<div style="width:240px">
        <button gbtSidebarRow type="button" title="Today" icon="calendar" detail="4" [current]="true"></button>
        <button gbtSidebarRow type="button" title="Notes" icon="folder" iconColor="#3a7bd5"></button>
        <button gbtSidebarRow type="button" title="Holidays" icon="folder" [indent]="14" detail="12"></button>
        <button gbtSidebarRow type="button" title="Work" subtitle="marie@example.org" icon="mail" warning="Sign in again"></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [SidebarRow] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
