import { Component } from '@angular/core'
import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Button } from '@masmarino/gabarit/button'
import { GlassButton } from '@masmarino/gabarit/glass-button'
import {
  Composer,
  ComposerContext,
  Attachment,
  ComposerHint,
  ComposerClosed,
  ComposerGate,
} from './composer'

@Component({
  imports: [
    Composer,
    ComposerContext,
    Attachment,
    ComposerHint,
    ComposerClosed,
    ComposerGate,
    Button,
    GlassButton,
  ],
  template: `<div style="display:grid;gap:14px;width:420px">
    <div>
      <gbt-composer-context title="Answer to Camille">See you there at noon</gbt-composer-context>
      <div style="display:flex;gap:6px;padding:0 14px 6px">
        <gbt-attachment name="Quote.pdf" size="120 KB" />
      </div>
      <gbt-composer-hint icon="clock" [error]="true"
        >Wait 5 seconds before the next message</gbt-composer-hint
      >
      <gbt-composer>
        <button
          before
          gbtGlassButton
          type="button"
          icon="plus"
          aria-label="Join a file"
          size="40"
        ></button>
        <textarea rows="1" placeholder="Message" aria-label="Message"></textarea>
        <button
          after
          gbtGlassButton
          type="button"
          icon="mic"
          aria-label="Voice message"
          size="40"
        ></button>
      </gbt-composer>
    </div>
    <gbt-composer-closed icon="lock">Only the moderators write here</gbt-composer-closed>
    <gbt-composer-gate title="Read the rules" detail="Before writing here" body="Be kind."
      ><gbt-button size="small" text="I accept"
    /></gbt-composer-gate>
  </div>`,
})
class Examples {}

describe('Composer', () => {
  it('puts the field between its buttons', () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    const composer: HTMLElement = fixture.nativeElement.querySelector('gbt-composer')
    expect([...composer.children].map((child) => child.tagName)).toEqual([
      'BUTTON',
      'DIV',
      'BUTTON',
    ])
    expect(composer.querySelector('textarea')).not.toBeNull()
  })

  it('sets aside what one answers, takes a file away', () => {
    for (const [type, name, label] of [
      [ComposerContext, 'cancelled', 'Cancel'],
      [Attachment, 'removed', 'Remove'],
    ] as const) {
      const fixture = TestBed.createComponent<ComposerContext | Attachment>(type)
      fixture.componentRef.setInput(type === ComposerContext ? 'title' : 'name', 'Camille')
      const gone = vi.fn()
      ;(fixture.componentInstance as unknown as Record<string, { subscribe(f: () => void): void }>)[
        name
      ].subscribe(gone)
      fixture.detectChanges()
      const button: HTMLButtonElement = fixture.nativeElement.querySelector('button')
      expect(button.getAttribute('aria-label')).toBe(label)
      button.click()
      expect(gone).toHaveBeenCalledOnce()
    }
  })

  it('says a refusal at once, a hint in its turn', () => {
    const fixture = TestBed.createComponent(ComposerHint)
    fixture.detectChanges()
    expect(fixture.nativeElement.getAttribute('role')).toBe('status')
    fixture.componentRef.setInput('error', true)
    fixture.detectChanges()
    expect(fixture.nativeElement.getAttribute('role')).toBe('alert')
  })

  it('has no a11y violations', async () => {
    const fixture = TestBed.createComponent(Examples)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })
})
