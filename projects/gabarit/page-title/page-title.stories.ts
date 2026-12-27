import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'

import { PageTitle } from './page-title'

const meta: Meta<PageTitle> = {
  title: 'Atoms/PageTitle',
  component: PageTitle,
}

export default meta
type Story = StoryObj<PageTitle>

const defaultTemplate = `<gbt-page-title title="Appearance" summary="The colours and the size of the text." />`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [PageTitle] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
