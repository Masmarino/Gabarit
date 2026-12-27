import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { CheckCircle } from './check-circle'

@Component({
  imports: [CheckCircle],
  template: `<div style="display:flex;gap:1rem">
    <gbt-check-circle label="Call the plumber" />
    <gbt-check-circle label="Buy bread" [checked]="true" />
    <gbt-check-circle label="Water the plants" size="28" tint="var(--accent)" [checked]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(CheckCircle)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('CheckCircle', () => {
  it('is a checkbox that says its state', () => {
    const { host } = setup({ label: 'Call the plumber' })
    const box = host.querySelector('[role=checkbox]')!
    expect(box.getAttribute('aria-label')).toBe('Call the plumber')
    expect(box.getAttribute('aria-checked')).toBe('false')
  })

  it('toggles on click, never when disabled', () => {
    const { fixture, host } = setup({ label: 'Call the plumber' })
    host.querySelector('button')!.click()
    expect(fixture.componentInstance.checked()).toBe(true)
    fixture.componentRef.setInput('disabled', true)
    fixture.detectChanges()
    host.querySelector('button')!.click()
    expect(fixture.componentInstance.checked()).toBe(true)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
