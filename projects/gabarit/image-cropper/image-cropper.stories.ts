import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { ImageCropper } from './image-cropper'

const meta: Meta<ImageCropper> = {
  title: 'Organisms/ImageCropper',
  component: ImageCropper,
}

export default meta
type Story = StoryObj<ImageCropper>

const defaultTemplate = `<gbt-image-cropper picture="data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 30'%3E%3Crect width='40' height='30' fill='%234b6d8c'/%3E%3Ccircle cx='28' cy='9' r='4' fill='%23f0c070'/%3E%3Cpath d='M0 30 14 12l9 11 5-6 12 13z' fill='%23263a4a'/%3E%3C/svg%3E" [shown]="{ x: -60, y: 0, width: 347, height: 260 }" label="Move with the arrows, zoom with plus and minus" />`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [ImageCropper] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
