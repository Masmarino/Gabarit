import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MentionCount } from '@masmarino/gabarit/mention-count'
import { ChannelRow, VoicePresenceRow } from './channel-row'

const meta: Meta<ChannelRow> = {
  title: 'Organisms/ChannelRow',
  component: ChannelRow,
}

export default meta
type Story = StoryObj<ChannelRow>

const defaultTemplate = `<div style="width:240px">
        <button gbtChannelRow type="button" title="general" [selected]="true"></button>
        <button gbtChannelRow type="button" title="photos" [news]="true"><gbt-mention-count [count]="3" /></button>
        <button gbtChannelRow type="button" title="archives" [faded]="true"></button>
        <button gbtChannelRow type="button" title="Lounge" icon="volume"></button>
        <gbt-voice-presence-row name="Marie" [speaking]="true" [live]="true"><gbt-avatar name="Marie Curie" size="sm" /></gbt-voice-presence-row>
        <gbt-voice-presence-row name="Sam" [muted]="true"><gbt-avatar name="Sam" size="sm" /></gbt-voice-presence-row>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ChannelRow, VoicePresenceRow, Avatar, MentionCount] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
