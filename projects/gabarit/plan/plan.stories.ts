import type { Meta, StoryObj } from '@storybook/angular-vite'
import { darkTheme } from '../.storybook/preview'
import { Icon } from '@masmarino/gabarit/icon'
import { LitCard, PlanCard, PathStep } from './plan'

const meta: Meta<LitCard> = {
  title: 'Organisms/Plan',
  component: LitCard,
}

export default meta
type Story = StoryObj<LitCard>

const defaultTemplate = `<div style="display:grid;gap:14px;width:400px">
        <gbt-lit-card color="#b8892b"><strong>Thank you for your support</strong></gbt-lit-card>
        <div role="radiogroup" aria-label="Plans" style="display:flex;gap:10px">
          <gbt-plan-card group="plan" name="Monthly" price="4.99 €" period="per month" [chosen]="true" />
          <gbt-plan-card group="plan" name="For life" price="199.99 €" period="once" />
        </div>
        <div role="list" aria-label="Path">
          <gbt-path-step title="First day" detail="A mark" state="reached"><gbt-icon drawing name="star" /></gbt-path-step>
          <gbt-path-step title="1 month" detail="A gold star" state="here"><gbt-icon drawing name="star" /></gbt-path-step>
          <gbt-path-step title="1 year" detail="A crown"><gbt-icon drawing name="star" /></gbt-path-step>
        </div>
      </div>`

export const Default: Story = {
  render: () => ({
    template: defaultTemplate,
    moduleMetadata: { imports: [LitCard, PlanCard, PathStep, Icon] },
  }),
}

export const Dark: Story = { ...Default, decorators: [darkTheme] }
