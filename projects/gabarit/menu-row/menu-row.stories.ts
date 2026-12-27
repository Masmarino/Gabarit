import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Panel } from '@masmarino/gabarit/panel'
import { MenuRow } from './menu-row'

const meta: Meta<MenuRow> = {
  title: 'Molecules/MenuRow',
  component: MenuRow,
}

export default meta
type Story = StoryObj<MenuRow>

const defaultTemplate = `<gbt-panel heading="Settings" style="display:block;width:320px">
        <button gbtMenuRow type="button" icon="bell" value="On">Notifications</button>
        <button gbtMenuRow type="button" icon="lock">Privacy</button>
      </gbt-panel>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MenuRow, Panel] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
