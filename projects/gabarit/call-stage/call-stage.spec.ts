import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import {
  CallBar,
  CallControl,
  CallStatus,
  CallLobby,
  SharePanel,
  SourceTile,
  ZoomControls,
} from './call-stage'

@Component({
  imports: [
    CallBar,
    CallControl,
    CallStatus,
    CallLobby,
    SharePanel,
    SourceTile,
    ZoomControls,
    Avatar,
  ],
  template: `<div style="width:400px;background:#0e0d0c;border-radius:14px;overflow:hidden">
    <gbt-call-status live trailing="3 people">End-to-end encrypted</gbt-call-status>
    <gbt-call-lobby title="Living room" who="Marie and Hugo" note="End-to-end encrypted"
      ><gbt-avatar face name="Marie Curie" /><gbt-avatar face name="Hugo Petit"
    /></gbt-call-lobby>
    <gbt-share-panel
      title="Share your screen"
      detail="Everyone in the room will see it."
      style="margin:0 12px 12px"
      ><div style="display:flex">
        <button gbtSourceTile type="button" title="Whole screen"></button
        ><button gbtSourceTile type="button" title="Notes" icon="file"></button></div
    ></gbt-share-panel>
    <gbt-zoom-controls level="×1.5" style="margin:0 12px 12px" />
    <gbt-call-bar label="Call"
      ><button gbtCallControl type="button" icon="mic" look="on" aria-label="Microphone"></button
      ><button gbtCallControl type="button" icon="video-off" aria-label="Camera"></button
      ><button gbtCallControl type="button" icon="phone" look="leave" aria-label="Leave"></button
    ></gbt-call-bar>
  </div>`,
})
class Examples {}

describe('CallBar', () => {
  it('says what one wants of the zoom', () => {
    const fixture = TestBed.createComponent(ZoomControls)
    fixture.componentRef.setInput('level', '×1.5')
    fixture.componentRef.setInput('most', true)
    fixture.detectChanges()
    const step = vi.fn()
    fixture.componentInstance.step.subscribe(step)
    const buttons: HTMLButtonElement[] = [...fixture.nativeElement.querySelectorAll('button')]
    buttons.forEach((button) => button.click())
    expect(step.mock.calls).toEqual([['out'], ['fit']])
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
