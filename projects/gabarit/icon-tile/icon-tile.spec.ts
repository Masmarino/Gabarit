import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { IconTile } from './icon-tile'

@Component({
  imports: [IconTile],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <gbt-icon-tile icon="file" />
    <gbt-icon-tile icon="calendar" [radius]="8" tint="var(--color-success-text)" />
    <gbt-icon-tile text="1" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(IconTile)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('IconTile', () => {
  it('holds an icon, or a figure', () => {
    const { fixture, host } = setup({ icon: 'file' })
    expect(host.querySelector('gbt-icon')).not.toBeNull()
    fixture.componentRef.setInput('icon', null)
    fixture.componentRef.setInput('text', '1')
    fixture.detectChanges()
    expect(host.textContent!.trim()).toBe('1')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
