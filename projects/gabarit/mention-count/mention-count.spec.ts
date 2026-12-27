import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { MentionCount } from './mention-count'

@Component({
  imports: [MentionCount],
  template: `<div style="display:flex;gap:1rem">
    <gbt-mention-count [count]="4" />
    <gbt-mention-count [count]="120" />
    <gbt-mention-count [count]="12" [accent]="true" />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(MentionCount)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('MentionCount', () => {
  it('writes the count, "99+" beyond, nothing at 0', () => {
    const { fixture, host } = setup({ count: 4 })
    expect(host.textContent!.trim()).toBe('4')
    fixture.componentRef.setInput('count', 120)
    fixture.detectChanges()
    expect(host.textContent!.trim()).toBe('99+')
    fixture.componentRef.setInput('count', 0)
    fixture.detectChanges()
    expect(host.querySelector('.gbt-mention-count')).toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
