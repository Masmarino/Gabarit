import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import {
  PickerTabs,
  PickerRailItem,
  PickerSection,
  PickerCell,
  PickerEmpty,
  PickerFoot,
} from './emoji-picker'

const meta: Meta<PickerTabs> = {
  title: 'Organisms/EmojiPicker',
  component: PickerTabs,
}

export default meta
type Story = StoryObj<PickerTabs>

const defaultTemplate = `<div style="display:grid;gap:10px;width:360px">
        <gbt-picker-tabs label="What to send" [tabs]="[{ id: 'emoji', label: 'Emojis', icon: 'smile' }, { id: 'sticker', label: 'Stickers', icon: 'star' }, { id: 'gif', label: 'GIFs', icon: 'image' }]" chosen="emoji" />
        <gbt-picker-tabs label="Which pictures" look="pills" [tabs]="[{ id: 'now', label: 'Trending', icon: 'activity' }, { id: 'mine', label: 'Favourites', icon: 'star' }]" chosen="now" />
        <div style="display:flex;gap:4px"><button gbtPickerRailItem type="button" aria-label="Faces" seen>😀</button><button gbtPickerRailItem type="button" aria-label="Animals">🐻</button></div>
        <gbt-picker-section title="Faces" icon="smile" [count]="3" />
        <div><button gbtPickerCell type="button" aria-label="Smile">😀</button><button gbtPickerCell type="button" aria-label="Laugh" chosen>😂</button><button gbtPickerCell type="button" aria-label="Wink">😉</button></div>
        <gbt-picker-empty title="No emoji found" detail="Try another word." />
        <gbt-picker-foot name="Laugh" from="Emojis" aside="⌘E"><span aria-hidden="true">😂</span></gbt-picker-foot>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [PickerTabs, PickerRailItem, PickerSection, PickerCell, PickerEmpty, PickerFoot],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
