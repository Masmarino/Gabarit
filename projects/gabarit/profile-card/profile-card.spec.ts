import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Avatar } from '@masmarino/gabarit/avatar'
import { MediaButton } from '@masmarino/gabarit/media-button'
import { ProfileCard, ProfileSection, ProfileReply } from './profile-card'

@Component({
  imports: [ProfileCard, ProfileSection, ProfileReply, Avatar, MediaButton],
  template: `<div style="display:flex;gap:16px">
    <gbt-profile-card label="Marie" tint="#3a6b8a">
      <button menu gbtMediaButton type="button" icon="ellipsis" aria-label="More"></button>
      <gbt-avatar picture name="Marie Curie" size="lg" />
      <strong>Marie Curie</strong>
      <gbt-profile-section title="About">Walks, mountains, chemistry.</gbt-profile-section>
      <gbt-profile-section title="Member since" [card]="true">3 March 2026</gbt-profile-section>
      <gbt-profile-reply placeholder="Message @marie" value="Hello" />
    </gbt-profile-card>
    <gbt-profile-card label="Hugo" tint="#7a3b9a" tintEnd="#1f7a6a" [themed]="true">
      <gbt-avatar picture name="Hugo Petit" size="lg" />
      <strong>Hugo Petit</strong>
      <gbt-profile-reply placeholder="Message @hugo" />
    </gbt-profile-card>
  </div>`,
})
class Examples {}

describe('ProfileCard', () => {
  it('sends what is written, not blanks', () => {
    const fixture = TestBed.createComponent(ProfileReply)
    fixture.componentRef.setInput('placeholder', 'Message @marie')
    const sent = vi.fn()
    fixture.componentInstance.sent.subscribe(sent)
    fixture.detectChanges()
    const field: HTMLInputElement = fixture.nativeElement.querySelector('input')
    expect(fixture.nativeElement.querySelector('button')).toBeNull()
    field.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter' }))
    expect(sent).not.toHaveBeenCalled()
    field.value = ' Hello '
    field.dispatchEvent(new Event('input'))
    fixture.detectChanges()
    fixture.nativeElement.querySelector('button').click()
    expect(sent).toHaveBeenCalledWith('Hello')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
