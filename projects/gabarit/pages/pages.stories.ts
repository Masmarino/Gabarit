import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { Form, FormRow, FormSection } from '@masmarino/gabarit/form'
import { SidebarRow } from '@masmarino/gabarit/sidebar-row'
import { ReadingPage, SidedPage, SettingsPage, WindowPage } from './pages'

const meta: Meta<ReadingPage> = {
  title: 'Pages/ReadingPage',
  component: ReadingPage,
}

export default meta
type Story = StoryObj<ReadingPage>

const defaultTemplate = `<div style="display:grid;gap:14px;width:480px">
        <gbt-settings-page style="height:230px" sectionsLabel="Settings" section="sounds" [page]="sounds">
          <button sections gbtSidebarRow type="button" icon="volume" title="Sounds" current></button>
          <button sections gbtSidebarRow type="button" icon="lock" title="Privacy"></button>
        </gbt-settings-page>
        <ng-template #sounds><gbt-form title="Sounds"><gbt-form-section note="Calls always ring."><gbt-form-row>Bell</gbt-form-row></gbt-form-section></gbt-form></ng-template>
        <gbt-sided-page style="height:120px" sideLabel="Folders" [sideWidth]="160">
          <button side gbtSidebarRow type="button" icon="folder" title="Holidays" current></button>
          <gbt-reading-page [top]="12" [margin]="16"><p style="margin:0">Boots, a torch, the map.</p></gbt-reading-page>
        </gbt-sided-page>
        <gbt-window-page style="height:120px" title="Welcome"><gbt-button text="Start" /></gbt-window-page>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: {
      imports: [
        ReadingPage,
        SidedPage,
        SettingsPage,
        WindowPage,
        Button,
        Form,
        FormRow,
        FormSection,
        SidebarRow,
      ],
    },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
