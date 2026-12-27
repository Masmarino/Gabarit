import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { InsetList, InsetRow } from './inset-list'

@Component({
  imports: [InsetList, InsetRow, Avatar],
  template: `<gbt-inset-list label="People" style="width:280px">
    <button gbtInsetRow type="button" [current]="true">
      <gbt-avatar name="Marie Curie" /> Marie
    </button>
    <button gbtInsetRow type="button"><gbt-avatar name="Hugo Petit" /> Hugo</button>
  </gbt-inset-list>`,
})
class Examples {}

describe('InsetList', () => {
  it('marks the chosen row', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const rows: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    expect(rows.map((row) => row.getAttribute('aria-current'))).toEqual(['true', null])
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
