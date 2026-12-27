import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Button } from '@masmarino/gabarit/button'
import { InvitationCard } from './invitation-card'

const meta: Meta<InvitationCard> = {
  title: 'Organisms/InvitationCard',
  component: InvitationCard,
}

export default meta
type Story = StoryObj<InvitationCard>

const defaultTemplate = `<div style="display:grid;gap:12px;width:340px">
        <gbt-invitation-card title="Team lunch" [lines]="['Friday, 12:30', 'Café des Arts']" note="From Camille"><gbt-button size="small" text="Accept" /><gbt-button size="small" variant="secondary" text="Decline" /></gbt-invitation-card>
        <gbt-invitation-card title="Meeting" [lines]="['Monday, 9:00']" status="Cancelled" [cancelled]="true" />
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [InvitationCard, Button] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
