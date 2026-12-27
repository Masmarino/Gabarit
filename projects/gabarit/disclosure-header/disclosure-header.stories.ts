import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { DisclosureHeader, SidebarLabel } from './disclosure-header'

const meta: Meta<DisclosureHeader> = {
  title: 'Molecules/DisclosureHeader',
  component: DisclosureHeader,
}

export default meta
type Story = StoryObj<DisclosureHeader>

const defaultTemplate = `<div style="display:grid;gap:12px;width:220px">
        <gbt-sidebar-label>Projects</gbt-sidebar-label>
        <gbt-disclosure-header title="camille@example.com"><button gbtMediaButton type="button" icon="refresh-cw" [size]="22" [iconSize]="12" aria-label="Refresh"></button></gbt-disclosure-header>
        <gbt-disclosure-header title="Archive" [open]="false" />
        <gbt-disclosure-header title="3 done" [open]="false" after />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [DisclosureHeader, SidebarLabel, MediaButton] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
