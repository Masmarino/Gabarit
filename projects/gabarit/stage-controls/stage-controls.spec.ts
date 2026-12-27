import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'

import { StageButton, StageTabs, StagePill, StageSwitch } from './stage-controls'

@Component({
  imports: [StageButton, StageTabs, StagePill, StageSwitch],
  template: `<div
    style="display:grid;gap:14px;width:300px;padding:16px;background:#171513;border-radius:14px"
  >
    <div style="display:flex;gap:8px">
      <button gbtStageButton type="button" icon="phone" tone="go">Join</button
      ><button gbtStageButton type="button" icon="monitor" tone="stop">Stop</button
      ><button gbtStageButton type="button" icon="monitor">Share</button>
    </div>
    <gbt-stage-tabs
      label="What to share"
      [tabs]="[
        { id: 'screens', label: 'Screens' },
        { id: 'windows', label: 'Windows' },
      ]"
      chosen="screens"
    />
    <div style="display:flex;gap:6px">
      <button gbtStagePill type="button" icon="monitor" chosen>Marie's screen</button
      ><button gbtStagePill type="button" icon="users">Everyone</button>
    </div>
    <button
      gbtStageSwitch
      type="button"
      icon="volume"
      title="Share the sound too"
      detail="What this computer plays"
      [on]="true"
    ></button>
  </div>`,
})
class Examples {}

describe('StageButton', () => {
  it('chooses a tab, and turns its switch', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const host: HTMLElement = fixture.nativeElement
    const tabs = [...host.querySelectorAll<HTMLInputElement>('gbt-stage-tabs input')]
    expect(tabs.map((tab) => tab.checked)).toEqual([true, false])
    const sound = host.querySelector<HTMLButtonElement>('[gbtStageSwitch]')!
    expect(sound.getAttribute('aria-checked')).toBe('true')
    sound.click()
    fixture.detectChanges()
    expect(sound.getAttribute('aria-checked')).toBe('false')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
