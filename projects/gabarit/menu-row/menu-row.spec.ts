import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Panel } from '@masmarino/gabarit/panel'
import { MenuRow } from './menu-row'

@Component({
  imports: [MenuRow, Panel],
  template: `<gbt-panel heading="Settings" style="display:block;width:320px">
    <button gbtMenuRow type="button" icon="bell" value="On">Notifications</button>
    <button gbtMenuRow type="button" icon="lock">Privacy</button>
  </gbt-panel>`,
})
class Examples {}

describe('MenuRow', () => {
  it('says its name and its value', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const row: HTMLElement = fixture.nativeElement.querySelector('button[gbtMenuRow]')
    expect(row.querySelector('.gbt-menu-row__title')!.textContent).toBe('Notifications')
    expect(row.querySelector('.gbt-menu-row__value')!.textContent).toBe('On')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
