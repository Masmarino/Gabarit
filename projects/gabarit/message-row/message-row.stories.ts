import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MessageRow } from './message-row'

const meta: Meta<MessageRow> = {
  title: 'Molecules/MessageRow',
  component: MessageRow,
}

export default meta
type Story = StoryObj<MessageRow>

const defaultTemplate = `<div style="width:400px">
        <gbt-message-row author="Marie" time="10:42"><gbt-avatar avatar name="Marie Curie" /> The refuge is booked.</gbt-message-row>
        <gbt-message-row author="Marie" time="10:43" [grouped]="true">See you on Saturday.</gbt-message-row>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [MessageRow, Avatar] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
