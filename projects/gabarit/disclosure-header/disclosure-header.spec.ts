import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { DisclosureHeader, SidebarLabel } from './disclosure-header'

@Component({
  imports: [DisclosureHeader, SidebarLabel, MediaButton],
  template: `<div style="display:grid;gap:12px;width:220px">
    <gbt-sidebar-label>Projects</gbt-sidebar-label>
    <gbt-disclosure-header title="camille@example.com"
      ><button
        gbtMediaButton
        type="button"
        icon="refresh-cw"
        [size]="22"
        [iconSize]="12"
        aria-label="Refresh"
      ></button
    ></gbt-disclosure-header>
    <gbt-disclosure-header title="Archive" [open]="false" />
    <gbt-disclosure-header title="3 done" [open]="false" after />
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(DisclosureHeader)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('DisclosureHeader', () => {
  it('folds and unfolds what follows', () => {
    const { fixture, host } = setup({ title: 'Archive', open: false })
    const button = host.querySelector('button')!
    expect(button.getAttribute('aria-expanded')).toBe('false')
    button.click()
    fixture.detectChanges()
    expect(fixture.componentInstance.open()).toBe(true)
    expect(button.getAttribute('aria-expanded')).toBe('true')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
