import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { ConversationRow, ConversationTile } from './conversation-row'

const meta: Meta<ConversationRow> = {
  title: 'Organisms/ConversationRow',
  component: ConversationRow,
}

export default meta
type Story = StoryObj<ConversationRow>

const defaultTemplate = `<div style="width:320px">
        <div style="display:flex;gap:4px">
          <button gbtConversationTile type="button" title="Marie" [unread]="true"><gbt-avatar name="Marie Curie" size="lg" /></button>
          <button gbtConversationTile type="button" title="The mountain weekend" [selected]="true"><gbt-avatar name="The Mountain" size="lg" /></button>
        </div>
        <button gbtConversationRow type="button" title="Camille" time="10:42" preview="See you there at noon, in front of the station" [selected]="true"><gbt-avatar name="Camille Roy" /></button>
        <button gbtConversationRow type="button" title="Hugo" time="09:00" typing="is typing…" [unread]="2"><gbt-avatar name="Hugo Petit" /></button>
        <button gbtConversationRow type="button" title="Karim" time="Monday" preview="Take your time!" [muted]="true"><gbt-avatar name="Karim Ali" /></button>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ConversationRow, ConversationTile, Avatar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
