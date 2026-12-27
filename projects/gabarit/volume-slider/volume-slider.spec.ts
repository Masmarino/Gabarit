import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { VolumeSlider } from './volume-slider'

@Component({
  imports: [VolumeSlider],
  template: `<div style="width:220px;padding:1rem;background:#1d1a17">
    <gbt-volume-slider label="Volume" [level]="0.6" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(VolumeSlider)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('VolumeSlider', () => {
  it('is a native range that says its level in percent', () => {
    const { host } = setup({ label: 'Volume', level: 0.6 })
    const range = host.querySelector('input')!
    expect(range.getAttribute('aria-label')).toBe('Volume')
    expect(range.getAttribute('aria-valuetext')).toBe('60 %')
  })

  it('follows the hand', () => {
    const { fixture, host } = setup({ label: 'Volume' })
    const range = host.querySelector('input')!
    range.value = '0.25'
    range.dispatchEvent(new Event('input'))
    expect(fixture.componentInstance.level()).toBe(0.25)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
