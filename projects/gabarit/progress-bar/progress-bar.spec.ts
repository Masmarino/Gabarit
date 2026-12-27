import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ProgressBar } from './progress-bar'

@Component({
  imports: [ProgressBar],
  template: `<div style="display:grid;gap:1rem;width:240px">
    <gbt-progress-bar label="Download" [share]="0.4" />
    <gbt-progress-bar
      label="Storage"
      [share]="0.75"
      from="var(--color-success-vivid-base)"
      height="10"
      glow="6"
    />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ProgressBar)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ProgressBar', () => {
  it('is a progress bar that says how far it has gone', () => {
    const { host } = setup({ share: 0.4, label: 'Download' })
    expect(host.getAttribute('role')).toBe('progressbar')
    expect(host.getAttribute('aria-valuenow')).toBe('40')
    expect(host.querySelector('span')!.style.width).toBe('40%')
  })

  it('stays between 0 and 100, whatever was computed', () => {
    expect(setup({ share: 3, label: 'a' }).host.getAttribute('aria-valuenow')).toBe('100')
    expect(setup({ share: NaN, label: 'a' }).host.getAttribute('aria-valuenow')).toBe('0')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
