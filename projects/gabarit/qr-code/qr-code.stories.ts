import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { QrCode } from './qr-code'

const meta: Meta<QrCode> = {
  title: 'Atoms/QrCode',
  component: QrCode,
}

export default meta
type Story = StoryObj<QrCode>

const defaultTemplate = `<gbt-qr-code label="Add Marie" [width]="3" [modules]="[true, false, true, false, true, false, true, true, false]" size="160" radius="12" />`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [QrCode] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
