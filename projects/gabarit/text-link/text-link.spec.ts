import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { TextLink } from './text-link'

@Component({
  imports: [TextLink],
  template: `<div style="display:flex;gap:1rem">
    <button gbtTextLink type="button">Retry</button>
    <button gbtTextLink type="button" icon="refresh-cw" [boxed]="true" [strong]="true">
      Refresh
    </button>
    <a gbtTextLink href="#help">Help</a>
  </div>`,
})
class Examples {}

describe('TextLink', () => {
  it('dresses a native button and a native link', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const host: HTMLElement = fixture.nativeElement
    expect(host.querySelectorAll('button.gbt-text-link').length).toBe(2)
    expect(host.querySelector('a.gbt-text-link')!.textContent!.trim()).toBe('Help')
    expect(host.querySelectorAll('gbt-icon').length).toBe(1)
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
