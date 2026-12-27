import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ProgressRing } from './progress-ring'

@Component({
  imports: [ProgressRing],
  template: `<div style="display:flex;gap:2rem;align-items:center">
    <gbt-progress-ring label="Download" [share]="0.3" />
    <gbt-progress-ring label="Timer" [share]="0.6" size="120" thickness="8"
      >12:30</gbt-progress-ring
    >
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ProgressRing)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ProgressRing', () => {
  it('draws its share of the turn', () => {
    const { host } = setup({ share: 0.6, label: 'Timer' })
    expect(host.getAttribute('aria-valuenow')).toBe('60')
    expect(host.querySelector('.gbt-progress-ring__done')!.getAttribute('stroke-dasharray')).toBe(
      '60 100',
    )
  })

  it('draws no dot at 0', () => {
    const { host } = setup({ share: 0, label: 'Timer' })
    expect(host.querySelector('.gbt-progress-ring__done')).toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
