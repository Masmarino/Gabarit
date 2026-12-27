import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { InvitationCard } from './invitation-card'

@Component({
  imports: [InvitationCard, Button],
  template: `<div style="display:grid;gap:12px;width:340px">
    <gbt-invitation-card
      title="Team lunch"
      [lines]="['Friday, 12:30', 'Café des Arts']"
      note="From Camille"
      ><gbt-button size="small" text="Accept" /><gbt-button
        size="small"
        variant="secondary"
        text="Decline"
    /></gbt-invitation-card>
    <gbt-invitation-card
      title="Meeting"
      [lines]="['Monday, 9:00']"
      status="Cancelled"
      [cancelled]="true"
    />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(InvitationCard)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('InvitationCard', () => {
  it('says when and where, and that it is cancelled', () => {
    const { host } = setup({
      title: 'Meeting',
      lines: ['Monday, 9:00'],
      status: 'Cancelled',
      cancelled: true,
    })
    expect(host.querySelector('h3')!.textContent).toBe('Meeting')
    expect(host.querySelector('.gbt-invitation-card__line')!.textContent).toBe('Monday, 9:00')
    expect(host.querySelector('.gbt-invitation-card__status')!.textContent).toBe('Cancelled')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
