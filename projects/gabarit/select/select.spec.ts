import { TestBed } from '@angular/core/testing'
import { expectNoA11yViolations } from '../src/testing/expect-no-a11y-violations'
import { Select } from './select'
import {
  ROLE_OPTIONS,
  SingleSelectHost,
  MultiSelectHost,
  SelectInsideEscapeListenerHost,
} from './testing/select-testing'

describe('Select', () => {
  it('reflects the form control value as the trigger label', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.componentInstance.form.controls.role.setValue('write')
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.textContent).toContain('write')
  })

  it('shows the placeholder when nothing is selected', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.textContent).toContain('Select…')
  })

  it('shows an English placeholder by default', () => {
    const fixture = TestBed.createComponent(Select)
    fixture.componentRef.setInput('options', [])
    fixture.detectChanges()
    expect(fixture.nativeElement.textContent).toContain('Select…')
  })

  describe('with no options', () => {
    function setupEmpty() {
      const fixture = TestBed.createComponent(Select)
      fixture.componentRef.setInput('options', [])
      fixture.detectChanges()
      return fixture
    }

    it("doesn't point aria-activedescendant at a nonexistent option when opened", () => {
      const fixture = setupEmpty()
      const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
      trigger.click()
      fixture.detectChanges()

      expect(trigger.getAttribute('aria-activedescendant')).toBeNull()
    })

    it('shows a message instead of an empty listbox', () => {
      const fixture = setupEmpty()
      fixture.nativeElement.querySelector('.gbt-select__trigger').click()
      fixture.detectChanges()

      expect(fixture.nativeElement.querySelector('.gbt-select__option')).toBeNull()
      expect(fixture.nativeElement.textContent).toContain('No options')
    })

    it('accepts a custom no-options message', () => {
      const fixture = setupEmpty()
      fixture.componentRef.setInput('noOptionsMessage', 'Aucune option')
      fixture.nativeElement.querySelector('.gbt-select__trigger').click()
      fixture.detectChanges()

      expect(fixture.nativeElement.textContent).toContain('Aucune option')
    })

    it('ignores ArrowDown/ArrowUp without moving an active index that does not exist', () => {
      const fixture = setupEmpty()
      const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
      trigger.click()
      fixture.detectChanges()

      trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowUp', bubbles: true }))
      fixture.detectChanges()
      trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))
      fixture.detectChanges()

      expect(trigger.getAttribute('aria-activedescendant')).toBeNull()
    })

    it('has no a11y violations when opened empty', async () => {
      const fixture = setupEmpty()
      fixture.nativeElement.querySelector('.gbt-select__trigger').click()
      fixture.detectChanges()
      await expectNoA11yViolations(fixture.nativeElement)
    })
  })

  it('opens the panel on trigger click and lists every option', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()

    const options: HTMLButtonElement[] = Array.from(
      fixture.nativeElement.querySelectorAll('.gbt-select__option'),
    )
    expect(options.length).toBe(2)
    expect(options[0].textContent).toContain('read')
    expect(options[1].textContent).toContain('write')
  })

  it('keeps options out of the tab order — navigation is aria-activedescendant, not real focus', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()

    fixture.nativeElement.querySelector('.gbt-select__trigger').click()
    fixture.detectChanges()

    const options: HTMLButtonElement[] = Array.from(
      fixture.nativeElement.querySelectorAll('.gbt-select__option'),
    )
    for (const option of options) {
      expect(option.getAttribute('tabindex')).toBe('-1')
    }
  })

  it('selecting an option updates the form control and closes the panel', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()

    const options: HTMLButtonElement[] = Array.from(
      fixture.nativeElement.querySelectorAll('.gbt-select__option'),
    )
    options[1].click()
    fixture.detectChanges()

    expect(fixture.componentInstance.form.controls.role.value).toBe('write')
    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).toBeNull()
  })

  it('closes the panel when clicking outside', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).not.toBeNull()

    document.body.click()
    fixture.detectChanges()

    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).toBeNull()
  })

  it('in multiple mode, accumulates selections and keeps the panel open', () => {
    const fixture = TestBed.createComponent(MultiSelectHost)
    fixture.detectChanges()
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()

    const options: HTMLButtonElement[] = Array.from(
      fixture.nativeElement.querySelectorAll('.gbt-select__option'),
    )
    options[0].click()
    fixture.detectChanges()
    options[1].click()
    fixture.detectChanges()

    expect(fixture.componentInstance.form.controls.severities.value).toEqual(['read', 'write'])
    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).not.toBeNull()
  })

  it('in multiple mode, clicking a selected option again deselects it', () => {
    const fixture = TestBed.createComponent(MultiSelectHost)
    fixture.componentInstance.form.controls.severities.setValue(['read', 'write'])
    fixture.detectChanges()
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()

    const options: HTMLButtonElement[] = Array.from(
      fixture.nativeElement.querySelectorAll('.gbt-select__option'),
    )
    options[0].click()
    fixture.detectChanges()

    expect(fixture.componentInstance.form.controls.severities.value).toEqual(['write'])
  })

  it('shows a checkmark next to selected options', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.componentInstance.form.controls.role.setValue('read')
    fixture.detectChanges()
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()

    const selectedOption = fixture.nativeElement.querySelector('.gbt-select__option--selected')
    expect(selectedOption).not.toBeNull()
    expect(selectedOption.querySelector('.gbt-select__option-check')).not.toBeNull()
  })

  it('disables the trigger button when the form control is disabled programmatically', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()

    fixture.componentInstance.form.controls.role.disable()
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.disabled).toBe(true)
  })

  it('exposes aria-required on the trigger when required is set', () => {
    const fixture = TestBed.createComponent(Select<string>)
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.componentRef.setInput('required', true)
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.getAttribute('aria-required')).toBe('true')
  })

  it('names the trigger via aria-labelledby, not the native label\'s `for` — a role="combobox" button ignores `for` under HTML-AAM', () => {
    const fixture = TestBed.createComponent(SingleSelectHost)
    fixture.detectChanges()

    const label: HTMLLabelElement = fixture.nativeElement.querySelector('.gbt-select__label')
    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')

    const labelledBy = trigger.getAttribute('aria-labelledby')
    expect(labelledBy).toBeTruthy()

    const accessibleName = labelledBy!
      .split(' ')
      .map((id) => fixture.nativeElement.querySelector(`#${id}`)?.textContent ?? '')
      .join(' ')
      .trim()

    expect(accessibleName).toContain('Rôle')
    expect(label.getAttribute('id')).toBe(labelledBy!.split(' ')[0])
  })

  it('names an unlabelled trigger by its placeholder (a role="combobox" button gets no name from its content)', () => {
    const fixture = TestBed.createComponent(Select<string>)
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.componentRef.setInput('placeholder', 'Filtrer par rôle')
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.getAttribute('aria-label')).toBe('Filtrer par rôle')
    expect(trigger.hasAttribute('aria-labelledby')).toBe(false)

    fixture.componentRef.setInput('label', 'Rôle')
    fixture.detectChanges()
    expect(trigger.hasAttribute('aria-label')).toBe(false)
    expect(trigger.hasAttribute('aria-labelledby')).toBe(true)
  })

  it('associates an error message with the trigger via aria-describedby/aria-invalid', () => {
    const fixture = TestBed.createComponent(Select<string>)
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.componentRef.setInput('errorMessage', 'Ce champ est requis.')
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.getAttribute('aria-invalid')).toBe('true')
    const describedBy = trigger.getAttribute('aria-describedby')
    expect(describedBy).toBeTruthy()
    const error: HTMLElement = fixture.nativeElement.querySelector(`#${describedBy}`)
    expect(error.textContent).toBe('Ce champ est requis.')
    expect(error.getAttribute('role')).toBe('alert')
  })

  it('uses an English default label for multiple selection', () => {
    const fixture = TestBed.createComponent(MultiSelectHost)
    fixture.componentInstance.form.controls.severities.setValue(['read', 'write'])
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.textContent).toContain('2 selected')
  })

  it('allows customizing the multiple-selection label', () => {
    const fixture = TestBed.createComponent(Select<string>)
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.componentRef.setInput('multiple', true)
    fixture.componentRef.setInput('selectedCountLabel', (count: number) => `${count} choisis`)
    fixture.componentRef.setInput('label', 'Rôles')
    fixture.detectChanges()
    fixture.componentInstance.writeValue(['read', 'write'])
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(trigger.textContent).toContain('2 choisis')
  })

  it('presents no accessibility violation, menu closed', async () => {
    const fixture = TestBed.createComponent(Select)
    fixture.componentRef.setInput('label', 'Rôle')
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('presents no accessibility violation, menu open', async () => {
    const fixture = TestBed.createComponent(Select)
    fixture.componentRef.setInput('label', 'Rôle')
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.detectChanges()
    fixture.nativeElement.querySelector('button').click()
    fixture.detectChanges()
    await expectNoA11yViolations(fixture.nativeElement)
  })

  it('defaults to the md size, opting into sm via a host class', () => {
    const fixture = TestBed.createComponent(Select)
    fixture.componentRef.setInput('label', 'Rôle')
    fixture.componentRef.setInput('options', ROLE_OPTIONS)
    fixture.detectChanges()
    expect(fixture.nativeElement.classList).not.toContain('gbt-select--sm')

    fixture.componentRef.setInput('size', 'sm')
    fixture.detectChanges()
    expect(fixture.nativeElement.classList).toContain('gbt-select--sm')
  })

  it('namespaces the trigger id per instance, so two gbt-select instances on the same page never collide', () => {
    const first = TestBed.createComponent(Select)
    first.componentRef.setInput('label', 'Rôle')
    first.componentRef.setInput('options', ROLE_OPTIONS)
    first.detectChanges()

    const second = TestBed.createComponent(Select)
    second.componentRef.setInput('label', 'Rôle')
    second.componentRef.setInput('options', ROLE_OPTIONS)
    second.detectChanges()

    const firstTriggerId = first.nativeElement.querySelector('button').id
    const secondTriggerId = second.nativeElement.querySelector('button').id

    expect(firstTriggerId).toBeTruthy()
    expect(secondTriggerId).toBeTruthy()
    expect(firstTriggerId).not.toBe(secondTriggerId)
  })

  it('Escape on an open panel closes only the panel — it does not reach an ancestor Escape listener (e.g. gbt-modal)', () => {
    const fixture = TestBed.createComponent(SelectInsideEscapeListenerHost)
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    trigger.click()
    fixture.detectChanges()
    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).not.toBeNull()

    trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    fixture.detectChanges()

    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).toBeNull()
    expect(fixture.componentInstance.ancestorEscapeCount).toBe(0)
  })

  it('Escape on a closed trigger is left alone — it still reaches an ancestor Escape listener (e.g. gbt-modal)', () => {
    const fixture = TestBed.createComponent(SelectInsideEscapeListenerHost)
    fixture.detectChanges()

    const trigger: HTMLButtonElement = fixture.nativeElement.querySelector('.gbt-select__trigger')
    expect(fixture.nativeElement.querySelector('.gbt-select__panel')).toBeNull()

    trigger.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
    fixture.detectChanges()

    expect(fixture.componentInstance.ancestorEscapeCount).toBe(1)
  })

  describe('additions: hint, hideLabel, fullWidth', () => {
    function setup(inputs: Record<string, unknown> = {}) {
      const fixture = TestBed.createComponent(Select)
      fixture.componentRef.setInput('label', 'Rôle')
      fixture.componentRef.setInput('options', ROLE_OPTIONS)
      for (const [name, value] of Object.entries(inputs)) {
        fixture.componentRef.setInput(name, value)
      }
      fixture.detectChanges()
      const host: HTMLElement = fixture.nativeElement
      return { fixture, host, trigger: host.querySelector('.gbt-select__trigger') as HTMLElement }
    }

    it('defaults: visible label, no hint, an inline-sized host', () => {
      const { host, trigger } = setup()
      expect(host.querySelector('.gbt-select__label')!.className).toBe('gbt-select__label')
      expect(host.querySelector('.gbt-select__hint')).toBeNull()
      expect(host.classList.contains('gbt-select--full')).toBe(false)
      expect(trigger.hasAttribute('aria-describedby')).toBe(false)
      expect(getComputedStyle(host).display).toBe('inline-block')
    })

    describe('hint', () => {
      it('renders the hint and describes the trigger with it', () => {
        const { host, trigger } = setup({ hint: 'Le rôle peut être changé plus tard.' })
        const hint: HTMLElement = host.querySelector('.gbt-select__hint')!
        expect(hint.textContent).toContain('Le rôle peut être changé plus tard.')
        expect(trigger.getAttribute('aria-describedby')).toBe(hint.id)
      })

      it('hides the hint, and drops it from aria-describedby, while an error shows', () => {
        const { host, trigger } = setup({ hint: 'Aide', errorMessage: 'Choisissez un rôle' })
        expect(host.querySelector('.gbt-select__hint')).toBeNull()
        const error: HTMLElement = host.querySelector('.gbt-select__error')!
        expect(trigger.getAttribute('aria-describedby')).toBe(error.id)
      })

      it('keeps the chip row in aria-describedby next to the hint', () => {
        const { fixture, trigger } = setup({
          hint: 'Aide',
          multiple: true,
          chips: true,
        })
        fixture.componentInstance.writeValue(['read'])
        fixture.detectChanges()
        const ids = trigger.getAttribute('aria-describedby')?.split(' ') ?? []
        expect(ids.length).toBe(2)
        for (const id of ids) {
          expect(fixture.nativeElement.querySelector(`#${id}`), id).not.toBeNull()
        }
        expect(fixture.nativeElement.querySelector(`#${ids[1]}`).className).toContain(
          'gbt-select__hint',
        )
      })

      it('namespaces the hint id per instance', () => {
        const { host } = setup({ id: 'role-select', hint: 'Aide' })
        expect(host.querySelector('.gbt-select__hint')!.id).toBe('role-select-hint')
      })

      it('presents no accessibility violation with a hint, with and without an error', async () => {
        const { fixture } = setup({ hint: 'Aide' })
        await expectNoA11yViolations(fixture.nativeElement)
        fixture.componentRef.setInput('errorMessage', 'Choisissez un rôle')
        fixture.detectChanges()
        await expectNoA11yViolations(fixture.nativeElement)
      })
    })

    describe('hideLabel', () => {
      it('keeps the label in the DOM, visually hidden, and still naming the trigger', async () => {
        const { fixture, host, trigger } = setup({ hideLabel: true })
        const label: HTMLElement = host.querySelector('.gbt-select__label')!
        expect(label.classList.contains('gbt-select__label--hidden')).toBe(true)
        expect(getComputedStyle(label).position).toBe('absolute')
        expect(label.textContent).toContain('Rôle')
        expect(trigger.getAttribute('aria-labelledby')!.split(' ')[0]).toBe(label.id)
        await expectNoA11yViolations(fixture.nativeElement)
      })
    })

    describe('fullWidth', () => {
      it('adds a host class and stretches the host to its container', () => {
        const { fixture, host } = setup()
        expect(host.classList.contains('gbt-select--full')).toBe(false)

        fixture.componentRef.setInput('fullWidth', true)
        fixture.detectChanges()
        expect(host.classList.contains('gbt-select--full')).toBe(true)
        const style = getComputedStyle(host)
        expect(style.display).toBe('block')
        expect(style.width).toBe('100%')
      })

      it('combines with the sm size', () => {
        const { host } = setup({ fullWidth: true, size: 'sm' })
        expect(host.classList.contains('gbt-select--full')).toBe(true)
        expect(host.classList.contains('gbt-select--sm')).toBe(true)
      })
    })
  })
})
