import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { LongList } from './long-list'

const meta: Meta<LongList> = {
  title: 'Organisms/LongList',
  component: LongList,
}

export default meta
type Story = StoryObj<LongList>

const defaultTemplate = `<gbt-long-list label="Conversation" fromEnd style="height:160px;width:280px">
        <p>Are you there?</p><p>Yes!</p><p>We leave at eight.</p><p>I bring the bread.</p><p>And the cheese?</p><p>The last message, in view.</p>
      </gbt-long-list>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [LongList] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
