import {
  Directive,
  ElementRef,
  Injector,
  type Signal,
  computed,
  contentChild,
  inject,
  input,
  linkedSignal,
  output,
  signal,
} from '@angular/core'
import type { Observable } from 'rxjs'
import { AuthFooterLink } from '../auth-footer/auth-footer'
import type { ActivateLabels } from '../labels/activate'
import type { ResetPasswordLabels } from '../labels/reset-password'
import { AUTH_PORT } from '../ports/auth.port'
import { type ActivateFailure, classifyActivateFailure } from './account-errors'
import { MIN_PASSWORD_LENGTH, passwordProblem, problemMessage } from './account-rules'
import { focusAfterRender, focusNow } from './focus-after-render'

type View = 'form' | 'success' | 'invalid'

/** A page opened from a link whose token is spent by choosing a password. */
@Directive()
export abstract class TokenPasswordForm {
  protected readonly auth = inject(AUTH_PORT)
  protected readonly host = inject<ElementRef<HTMLElement>>(ElementRef)
  protected readonly injector = inject(Injector)

  token = input<string | null>(null)
  minPasswordLength = input(MIN_PASSWORD_LENGTH)
  signIn = output<void>()

  protected abstract readonly id: string
  protected abstract readonly text: Signal<ActivateLabels | ResetPasswordLabels>
  protected readonly signInLink = contentChild(AuthFooterLink)
  protected readonly passwordHint = computed(() =>
    this.text().passwordHint(this.minPasswordLength()),
  )

  private readonly spent = linkedSignal({ source: this.token, computation: () => false })
  view = linkedSignal<View>(() => (this.token() ? 'form' : 'invalid'))
  protected password = signal('')
  protected confirmation = signal('')
  error = signal('')
  submitting = signal(false)
  protected attempted = signal(false)

  protected passwordFieldError = computed(() =>
    this.attempted()
      ? problemMessage(passwordProblem(this.password(), this.minPasswordLength()), {
          empty: this.text().passwordEmpty,
          'too-short': this.text().passwordTooShort(this.minPasswordLength()),
        })
      : null,
  )
  protected confirmationFieldError = computed(() =>
    this.attempted() ? this.confirmationProblem() : null,
  )

  constructor() {
    focusAfterRender(this.host, this.injector, () =>
      this.view() === 'form' ? this.field(this.firstField()) : 'h1',
    )
  }

  protected abstract send(token: string): Observable<void>

  protected abstract succeeded(): void

  submit(): void {
    const token = this.spent() ? null : this.token()
    if (this.submitting() || this.view() !== 'form' || !token) {
      return
    }
    this.error.set('')
    this.attempted.set(true)
    const wrongField = this.firstWrongField()
    if (wrongField) {
      focusNow(this.host, this.field(wrongField))
      return
    }
    this.submitting.set(true)
    this.send(token).subscribe({
      next: () => {
        this.submitting.set(false)
        this.leave('success')
        this.succeeded()
      },
      error: (err: unknown) => {
        this.submitting.set(false)
        this.failed(classifyActivateFailure(err))
      },
    })
  }

  protected firstField(): string {
    return 'password'
  }

  protected firstWrongField(): string | null {
    if (passwordProblem(this.password(), this.minPasswordLength())) {
      return 'password'
    }
    return this.confirmationProblem() ? 'confirmation' : null
  }

  protected failureMessage(failure: ActivateFailure): string {
    const text = this.text()
    switch (failure) {
      case 'weak-password':
        return text.weakPassword(this.minPasswordLength())
      case 'rate-limited':
        return text.tooManyAttempts
      default:
        return text.failed
    }
  }

  private failed(failure: ActivateFailure): void {
    if (failure === 'invalid-link') {
      this.leave('invalid')
      return
    }
    this.error.set(this.failureMessage(failure))
    focusAfterRender(this.host, this.injector, this.field(this.firstField()))
  }

  private leave(view: View): void {
    this.spent.set(true)
    this.password.set('')
    this.confirmation.set('')
    this.attempted.set(false)
    this.view.set(view)
    focusAfterRender(this.host, this.injector, 'h1')
  }

  private confirmationProblem(): string | null {
    if (this.confirmation() === '') {
      return this.text().confirmationEmpty
    }
    return this.confirmation() === this.password() ? null : this.text().mismatch
  }

  private field(name: string): string {
    return `#${this.id}-${name}`
  }
}
