import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { ColorSwatch } from './color-swatch'

@Component({
  imports: [ColorSwatch],
  template: `<div style="display:flex;gap:.5rem;align-items:center">
    <gbt-color-swatch label="No colour" />
    <gbt-color-swatch label="Rust" color="#c2502d" [selected]="true" />
    <gbt-color-swatch label="Green" color="#2f7d5b" />
    <gbt-color-swatch
      label="Indigo"
      color="#4c5bd4"
      size="28"
      [tight]="true"
      [check]="true"
      [selected]="true"
    />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ColorSwatch)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ColorSwatch', () => {
  it('names the colour and tells whether it is chosen', () => {
    const { host } = setup({ label: 'Rust', color: '#c2502d', selected: true })
    const button = host.querySelector('button')!
    expect(button.getAttribute('aria-label')).toBe('Rust')
    expect(button.getAttribute('aria-pressed')).toBe('true')
  })

  it('strikes "no colour" through', () => {
    const { host } = setup({ label: 'No colour' })
    expect(host.querySelector('.gbt-color-swatch__round--none gbt-icon')).not.toBeNull()
  })

  it('tells it is clicked', () => {
    const { fixture, host } = setup({ label: 'Rust', color: 'red' })
    const chosen = vi.fn()
    fixture.componentInstance.choose.subscribe(chosen)
    host.querySelector('button')!.click()
    expect(chosen).toHaveBeenCalledOnce()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
