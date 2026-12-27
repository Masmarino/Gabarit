import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { InsetList, InsetRow } from './inset-list'

const meta: Meta<InsetList> = {
  title: 'Organisms/InsetList',
  component: InsetList,
}

export default meta
type Story = StoryObj<InsetList>

const defaultTemplate = `<gbt-inset-list label="People" style="width:280px">
        <button gbtInsetRow type="button" [current]="true"><gbt-avatar name="Marie Curie" /> Marie</button>
        <button gbtInsetRow type="button"><gbt-avatar name="Hugo Petit" /> Hugo</button>
      </gbt-inset-list>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [InsetList, InsetRow, Avatar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
