import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { GroupLabel } from './group-label'

@Component({
  imports: [GroupLabel],
  template: `<gbt-group-label id="members">Members</gbt-group-label>
    <ul aria-labelledby="members">
      <li>Marie</li>
    </ul>
    <gbt-group-label [quiet]="true">Offline</gbt-group-label>`,
})
class Examples {}

describe('GroupLabel', () => {
  it('writes the title', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('gbt-group-label').textContent).toBe('Members')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
