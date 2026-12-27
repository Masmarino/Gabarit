import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { MediaButton } from './media-button'

@Component({
  imports: [MediaButton],
  template: `<div style="display:flex;gap:1rem;align-items:center;padding:1rem;background:#1d1a17">
    <button
      gbtMediaButton
      type="button"
      icon="mic"
      aria-label="Microphone"
      ground="#3a352f"
      ink="#fff"
      [toggled]="true"
    ></button>
    <button
      gbtMediaButton
      type="button"
      icon="phone"
      aria-label="Hang up"
      ground="#c0392b"
      ink="#fff"
      size="44"
      iconSize="20"
    ></button>
    <button gbtMediaButton type="button" icon="skip-forward" aria-label="Next" ink="#fff"></button>
  </div>`,
})
class Examples {}

describe('MediaButton', () => {
  it('is a switch only when it has a state', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const [mic, hang]: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    expect(mic.getAttribute('role')).toBe('switch')
    expect(mic.getAttribute('aria-checked')).toBe('true')
    expect(hang.getAttribute('role')).toBeNull()
    expect(hang.getAttribute('aria-label')).toBe('Hang up')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
