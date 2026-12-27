import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { KeyCap } from './key-cap'

@Component({
  imports: [KeyCap],
  template: `<p>Open the search: <gbt-key-cap>⌘ K</gbt-key-cap></p>`,
})
class Examples {}

describe('KeyCap', () => {
  it('is a kbd', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('kbd').textContent).toBe('⌘ K')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
