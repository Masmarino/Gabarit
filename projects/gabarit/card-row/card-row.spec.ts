import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { CheckCircle } from '@masmarino/gabarit/check-circle'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { CardRow } from './card-row'

@Component({
  imports: [CardRow, CheckCircle, MediaButton],
  template: `<div style="display:grid;gap:8px;width:380px">
    <gbt-card-row title="Call the plumber" note="Kitchen"
      ><gbt-check-circle leading label="Call the plumber" /><span details>Today · 14:00</span
      ><button actions gbtMediaButton type="button" icon="trash-2" aria-label="Delete"></button
    ></gbt-card-row>
    <gbt-card-row title="Water the plants" [done]="true"
      ><gbt-check-circle leading label="Water the plants" [checked]="true"
    /></gbt-card-row>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(CardRow)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('CardRow', () => {
  it('strikes what is done', () => {
    const { host } = setup({ title: 'Water the plants', done: true })
    expect(host.classList).toContain('gbt-card-row--done')
    expect(host.querySelector('.gbt-card-row__title')!.textContent).toBe('Water the plants')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
