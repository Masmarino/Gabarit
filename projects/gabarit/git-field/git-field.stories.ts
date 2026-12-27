import { type Meta, type StoryObj, moduleMetadata } from '@storybook/angular-vite'
import { expect } from 'storybook/test'
import { AuthPanel } from '../auth/auth-panel/auth-panel'
import { STORY_LOGO } from '../auth/testing/auth-story-helpers'
import { GitField } from './git-field'

const meta: Meta<GitField> = {
  title: 'Layouts/GitField',
  component: GitField,
  tags: ['autodocs'],
  parameters: { layout: 'fullscreen' },
  decorators: [moduleMetadata({ imports: [AuthPanel] })],
}

export default meta
type Story = StoryObj<GitField>

export const BehindTheSignInPanel: Story = {
  render: () => ({
    template: `<gbt-auth-panel heading="Sign in" intro="One sentence that explains what the page asks for.">
  <gbt-git-field auth-backdrop />
  ${STORY_LOGO}
  <p style="margin: 0; color: var(--text-secondary); font-size: 0.875rem; text-align: center;">The page's form.</p>
</gbt-auth-panel>`,
  }),
  play: async ({ canvasElement }) => {
    const field = canvasElement.querySelector('main.gbt-auth-panel > gbt-git-field')!
    await expect(field).toBeTruthy()
    await expect(field.getAttribute('aria-hidden')).toBe('true')
  },
}

export const OnADarkBand: Story = {
  render: () => ({
    template: `<section style="position: relative; isolation: isolate; min-height: 22rem; background: var(--frame);">
  <gbt-git-field />
</section>`,
  }),
}
