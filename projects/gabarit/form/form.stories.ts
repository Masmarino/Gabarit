import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { Form, FormSection, FormRow, FormRowButton, LabeledContent } from './form'

const meta: Meta<Form> = {
  title: 'Organisms/Form',
  component: Form,
}

export default meta
type Story = StoryObj<Form>

const defaultTemplate = `<div style="width:400px">
        <gbt-form title="Notifications" detail="What reaches you, and when.">
          <gbt-form-section title="Sounds" icon="volume" note="Calls always ring.">
            <gbt-form-row><gbt-labeled-content title="Sound">Bell</gbt-labeled-content></gbt-form-row>
            <gbt-form-row><gbt-labeled-content title="Quiet hours">22:00 – 7:00</gbt-labeled-content></gbt-form-row>
            <button gbtFormRowButton type="button" icon="plus">Add a sound</button>
          </gbt-form-section>
          <gbt-form-section title="This device" separated>
            <gbt-form-row><gbt-labeled-content title="Name">Mac</gbt-labeled-content></gbt-form-row>
            <button gbtFormRowButton type="button" icon="trash-2" destructive>Remove this device</button>
          </gbt-form-section>
        </gbt-form>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [Form, FormSection, FormRow, FormRowButton, LabeledContent] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
