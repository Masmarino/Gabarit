import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { HoverActions } from './hover-actions'

@Component({
  imports: [HoverActions, MediaButton],
  template: `<div
    class="gbt-hover-group"
    tabindex="0"
    role="group"
    aria-label="A note"
    style="position:relative;width:260px;padding:14px;border:1px solid var(--gbt-hairline);border-radius:10px"
  >
    Put the pointer on this note
    <gbt-hover-actions
      ><button
        gbtMediaButton
        type="button"
        icon="pin"
        aria-label="Pin"
        size="26"
        iconSize="13"
      ></button
      ><button
        gbtMediaButton
        type="button"
        icon="x"
        aria-label="Delete"
        size="26"
        iconSize="13"
      ></button
    ></gbt-hover-actions>
  </div>`,
})
class Examples {}

describe('HoverActions', () => {
  it('stays in the page for the keyboard and for a screen reader', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const actions: HTMLElement = fixture.nativeElement.querySelector('gbt-hover-actions')
    expect(actions.querySelectorAll('button').length).toBe(2)
    expect(actions.getAttribute('aria-hidden')).toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
