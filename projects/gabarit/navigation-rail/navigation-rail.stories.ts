import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Disc } from '@masmarino/gabarit/disc'
import { NavigationRail, RailItem, RailButton, RailSearch } from './navigation-rail'

const meta: Meta<NavigationRail> = {
  title: 'Organisms/NavigationRail',
  component: NavigationRail,
}

export default meta
type Story = StoryObj<NavigationRail>

const defaultTemplate = `<gbt-navigation-rail style="height:380px">
        <gbt-disc brand size="36">G</gbt-disc>
        <button gbtRailSearch type="button" title="Search" shortcut="⌘K" keys="Meta+K"></button>
        <button gbtRailItem type="button" icon="message-circle" [current]="true">Messages</button>
        <button gbtRailItem type="button" icon="users" [count]="3">Groups</button>
        <button gbtRailItem type="button" icon="calendar">Calendar</button>
        <button foot gbtRailButton type="button" icon="mic" aria-label="Voice" [on]="true" [busy]="true"></button>
        <button foot gbtRailButton type="button" icon="bell" aria-label="Notifications"></button>
        <button foot gbtRailButton type="button" icon="settings" aria-label="Settings" [large]="true"></button>
      </gbt-navigation-rail>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [NavigationRail, RailItem, RailButton, RailSearch, Disc] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
