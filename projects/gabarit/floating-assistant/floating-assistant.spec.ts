import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Icon } from '@masmarino/gabarit/icon'
import { FloatingBubble, DropDisc, PointedPanel } from './floating-assistant'

@Component({
  imports: [FloatingBubble, DropDisc, PointedPanel, Icon],
  template: `<div style="display:flex;gap:24px;align-items:center;padding:12px">
    <button gbtFloatingBubble type="button" aria-label="Open the assistant">
      <gbt-icon name="sparkles" />
    </button>
    <gbt-pointed-panel label="Assistant" style="width:220px"
      ><p style="margin:14px">How can I help?</p></gbt-pointed-panel
    >
    <gbt-drop-disc />
    <gbt-drop-disc [near]="true" />
  </div>`,
})
class Examples {}

describe('FloatingBubble', () => {
  it('takes the size it is given, and goes back among the buttons', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const bubble: HTMLElement = fixture.nativeElement.querySelector('button')
    expect(bubble.style.width).toBe('56px')
    expect(bubble.classList).not.toContain('gbt-floating-bubble--docked')
  })

  it('turns its point to what it belongs to', () => {
    const fixture = TestBed.createComponent(PointedPanel)
    fixture.componentRef.setInput('label', 'Assistant')
    fixture.componentRef.setInput('side', 'top')
    fixture.componentRef.setInput('at', 40)
    fixture.detectChanges()
    expect(fixture.nativeElement.dataset.side).toBe('top')
    expect(fixture.nativeElement.style.getPropertyValue('--at')).toBe('40px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
