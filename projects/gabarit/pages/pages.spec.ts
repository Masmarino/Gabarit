import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { Form, FormRow, FormSection } from '@masmarino/gabarit/form'
import { SidebarRow } from '@masmarino/gabarit/sidebar-row'
import { ReadingPage, SidedPage, SettingsPage, WindowPage } from './pages'

@Component({
  imports: [
    ReadingPage,
    SidedPage,
    SettingsPage,
    WindowPage,
    Button,
    Form,
    FormRow,
    FormSection,
    SidebarRow,
  ],
  template: `<div style="display:grid;gap:14px;width:480px">
    <gbt-settings-page
      style="height:230px"
      sectionsLabel="Settings"
      section="sounds"
      [page]="sounds"
    >
      <button sections gbtSidebarRow type="button" icon="volume" title="Sounds" current></button>
      <button sections gbtSidebarRow type="button" icon="lock" title="Privacy"></button>
    </gbt-settings-page>
    <ng-template #sounds
      ><gbt-form title="Sounds"
        ><gbt-form-section note="Calls always ring."
          ><gbt-form-row>Bell</gbt-form-row></gbt-form-section
        ></gbt-form
      ></ng-template
    >
    <gbt-sided-page style="height:120px" sideLabel="Folders" [sideWidth]="160">
      <button side gbtSidebarRow type="button" icon="folder" title="Holidays" current></button>
      <gbt-reading-page [top]="12" [margin]="16"
        ><p style="margin:0">Boots, a torch, the map.</p></gbt-reading-page
      >
    </gbt-sided-page>
    <gbt-window-page style="height:120px" title="Welcome"
      ><gbt-button text="Start"
    /></gbt-window-page>
  </div>`,
})
class Examples {}

function setup(inputs: Record<string, unknown> = {}) {
  const fixture = TestBed.createComponent(ReadingPage)
  for (const [name, value] of Object.entries(inputs)) fixture.componentRef.setInput(name, value)
  fixture.detectChanges()
  return { fixture, host: fixture.nativeElement as HTMLElement }
}

describe('ReadingPage', () => {
  it('lays the page of the open section beside the sections', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const host: HTMLElement = fixture.nativeElement
    expect(host.querySelector('nav')!.getAttribute('aria-label')).toBe('Settings')
    expect(host.querySelector('.gbt-settings-page__open')!.textContent).toContain(
      'Calls always ring.',
    )
  })

  it('holds its text in a column', () => {
    const { host } = setup({ width: 720 })
    expect(host.style.getPropertyValue('--width')).toBe('720px')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
