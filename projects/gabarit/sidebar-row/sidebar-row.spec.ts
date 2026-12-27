import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { SidebarRow } from './sidebar-row'

@Component({
  imports: [SidebarRow],
  template: `<div style="width:240px">
    <button
      gbtSidebarRow
      type="button"
      title="Today"
      icon="calendar"
      detail="4"
      [current]="true"
    ></button>
    <button gbtSidebarRow type="button" title="Notes" icon="folder" iconColor="#3a7bd5"></button>
    <button
      gbtSidebarRow
      type="button"
      title="Holidays"
      icon="folder"
      [indent]="14"
      detail="12"
    ></button>
    <button
      gbtSidebarRow
      type="button"
      title="Work"
      subtitle="marie@example.org"
      icon="mail"
      warning="Sign in again"
    ></button>
  </div>`,
})
class Examples {}

describe('SidebarRow', () => {
  it('marks the open one, says its warning', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const rows: HTMLElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    expect(rows[0].getAttribute('aria-current')).toBe('page')
    expect(rows[2].style.paddingInlineStart).toBe('24px')
    expect(rows[3].textContent).toContain('Sign in again')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
