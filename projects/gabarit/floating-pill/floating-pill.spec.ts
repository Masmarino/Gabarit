import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { FloatingPill, BarPill, BackButton } from './floating-pill'

@Component({
  imports: [FloatingPill, BarPill, BackButton],
  template: `<div style="display:flex;gap:12px;align-items:center;flex-wrap:wrap">
    <button gbtFloatingPill type="button">New messages</button>
    <button gbtBarPill type="button" icon="download">Update</button>
    <button gbtBarPill type="button" icon="phone" color="#1f6b45" [large]="true">Join</button>
    <button gbtBackButton type="button">Music</button>
  </div>`,
})
class Examples {}

describe('FloatingPill', () => {
  it('dresses native buttons', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const buttons: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    expect(buttons.map((button) => button.textContent!.trim())).toEqual([
      'New messages',
      'Update',
      'Join',
      'Music',
    ])
    expect(buttons[2].style.backgroundColor).not.toBe('')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
