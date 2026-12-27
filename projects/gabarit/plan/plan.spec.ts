import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Icon } from '@masmarino/gabarit/icon'
import { LitCard, PlanCard, PathStep } from './plan'

@Component({
  imports: [LitCard, PlanCard, PathStep, Icon],
  template: `<div style="display:grid;gap:14px;width:400px">
    <gbt-lit-card color="#b8892b"><strong>Thank you for your support</strong></gbt-lit-card>
    <div role="radiogroup" aria-label="Plans" style="display:flex;gap:10px">
      <gbt-plan-card
        group="plan"
        name="Monthly"
        price="4.99 €"
        period="per month"
        [chosen]="true"
      />
      <gbt-plan-card group="plan" name="For life" price="199.99 €" period="once" />
    </div>
    <div role="list" aria-label="Path">
      <gbt-path-step title="First day" detail="A mark" state="reached"
        ><gbt-icon drawing name="star"
      /></gbt-path-step>
      <gbt-path-step title="1 month" detail="A gold star" state="here"
        ><gbt-icon drawing name="star"
      /></gbt-path-step>
      <gbt-path-step title="1 year" detail="A crown"
        ><gbt-icon drawing name="star"
      /></gbt-path-step>
    </div>
  </div>`,
})
class Examples {}

describe('LitCard', () => {
  it('is a native choice, said with its price', () => {
    const fixture = TestBed.createComponent(PlanCard)
    for (const [name, value] of Object.entries({
      group: 'plan',
      name: 'Monthly',
      price: '4.99 €',
      period: 'per month',
    }))
      fixture.componentRef.setInput(name, value)
    const chosen = vi.fn()
    fixture.componentInstance.choose.subscribe(chosen)
    fixture.detectChanges()
    fixture.nativeElement.querySelector('input').click()
    expect(chosen).toHaveBeenCalledOnce()
    expect(fixture.nativeElement.querySelector('label').textContent).toContain('4.99 €')
  })

  it('says which steps are reached, and where one is', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const steps: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('gbt-path-step')]
    expect(steps.map((step) => step.getAttribute('aria-current'))).toEqual([null, 'step', null])
    expect(steps[0].textContent).toContain('reached')
    expect(steps[2].textContent).not.toContain('reached')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
