import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { GlassButton } from './glass-button'

@Component({
  imports: [GlassButton],
  template: `<div style="display:flex;gap:1rem;align-items:center">
    <button gbtGlassButton type="button" icon="x" aria-label="Close"></button>
    <button gbtGlassButton type="button" icon="plus" aria-label="Add" size="44"></button>
  </div>`,
})
class Examples {}

describe('GlassButton', () => {
  it('names a native button by its label', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const button: HTMLElement = fixture.nativeElement.querySelector('button')
    expect(button.getAttribute('aria-label')).toBe('Close')
    expect(button.querySelector('gbt-icon')).not.toBeNull()
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
