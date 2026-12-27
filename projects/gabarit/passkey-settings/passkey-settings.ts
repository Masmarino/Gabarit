import { NgTemplateOutlet } from '@angular/common'
import {
  ChangeDetectionStrategy,
  Component,
  DestroyRef,
  ElementRef,
  Injector,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
} from '@angular/core'
import { FormsModule } from '@angular/forms'
import { catchError, forkJoin, of } from 'rxjs'
import { Button } from '@masmarino/gabarit/button'
import { IconMarker } from '@masmarino/gabarit/icon-marker'
import { GbtInput } from '@masmarino/gabarit/input'
import { SaveStatus } from '@masmarino/gabarit/save-status'
import { Alert } from '@masmarino/gabarit/alert'
import { Card } from '@masmarino/gabarit/card'
import { EmptyState } from '@masmarino/gabarit/empty-state'
import { SkeletonList } from '@masmarino/gabarit/skeleton-list'
import { ConfirmDangerModal } from '@masmarino/gabarit/confirm-danger-modal'
import { GbtDateTimePipe, GbtRelativeTimePipe } from '@masmarino/gabarit/format'
import {
  DEFAULT_PASSKEY_SETTINGS_LABELS,
  type PasskeySettingsLabels,
  authLabels,
  AUTH_PORT,
  MFA_PORT,
  type Passkey,
  focusAfterRender,
  classifyPasswordFailure,
  MfaSettingsState,
  PASSKEY_NAME_MAX,
  passkeyNameProblem,
  isAuthPortError,
  classifyPasskeyError,
  createPasskeyCredential,
  passkeysSupported,
  PasskeyCeremony,
  PasswordPrompt,
} from '@masmarino/gabarit/auth'
import { addFailureMessage } from './add-failure-message'

type View = 'loading' | 'failed' | 'ready' | 'revoked'

let nextId = 0

const ABSOLUTE_AFTER_DAYS = 30
const DAY = 86_400_000

@Component({
  selector: 'gbt-passkey-settings',
  imports: [
    FormsModule,
    NgTemplateOutlet,
    Alert,
    EmptyState,
    Button,
    GbtInput,
    IconMarker,
    SaveStatus,
    SkeletonList,
    ConfirmDangerModal,
    Card,
    GbtRelativeTimePipe,
    GbtDateTimePipe,
  ],
  templateUrl: './passkey-settings.html',
  styleUrl: './passkey-settings.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class PasskeySettings {
  private readonly mfa = inject(MFA_PORT)
  private readonly auth = inject(AUTH_PORT, { optional: true })
  private readonly state = inject(MfaSettingsState)
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef)
  private readonly injector = inject(Injector)

  labels = input<Partial<PasskeySettingsLabels>>({})
  locale = input<string | null>(null)
  sessionRevoked = output<void>()

  protected readonly text = authLabels(
    'passkeySettings',
    DEFAULT_PASSKEY_SETTINGS_LABELS,
    this.labels,
  )
  protected readonly id = `gbt-passkey-settings-${nextId++}`
  protected readonly relativeOptions = computed(() => ({
    style: 'short' as const,
    maxUnit: 'day' as const,
    absoluteAfterDays: ABSOLUTE_AFTER_DAYS,
    locale: this.locale() ?? undefined,
  }))
  protected readonly dateOptions = computed(() => ({
    day: '2-digit' as const,
    month: '2-digit' as const,
    year: 'numeric' as const,
    hour: '2-digit' as const,
    minute: '2-digit' as const,
    locale: this.locale() ?? undefined,
  }))
  protected readonly absolute = (iso: string): boolean =>
    Math.abs(Date.now() - Date.parse(iso)) >= ABSOLUTE_AFTER_DAYS * DAY

  protected view = signal<View>('loading')
  protected passkeys = signal<Passkey[]>([])
  protected totpEnabled = signal(false)
  private serverAvailable = signal<boolean | null>(null)
  private readonly browserSupported = passkeysSupported()

  protected blockedReason = computed(() => {
    if (!this.browserSupported) {
      return this.text().browserBlocked
    }
    return this.serverAvailable() === false ? this.text().serverBlocked : null
  })

  protected result = signal<string | null>(null)

  protected adding = signal(false)
  protected name = signal('')
  protected nameError = signal<string | null>(null)
  private readonly addPrompt = new PasswordPrompt()
  protected readonly password = this.addPrompt.password
  protected readonly passwordError = this.addPrompt.error
  protected readonly notice = this.addPrompt.notice
  protected noticeVariant = signal<'error' | 'info'>('error')
  protected busy = signal(false)
  protected promptOpen = signal(false)
  private readonly ceremony = new PasskeyCeremony()

  protected deleting = signal<Passkey | null>(null)
  private readonly deletePrompt = new PasswordPrompt()
  protected readonly deletePassword = this.deletePrompt.password
  protected readonly deletePasswordError = this.deletePrompt.error
  protected readonly deleteNotice = this.deletePrompt.notice
  protected confirmingDelete = signal(false)
  protected deleteBusy = signal(false)

  protected count = computed(() =>
    this.view() === 'ready' && this.passkeys().length > 0 ? this.passkeys().length : null,
  )
  protected appBusy = this.state.appFlowActive
  protected lastFactor = computed(
    () => this.passkeys().length === 1 && !(this.state.totpEnabled() ?? this.totpEnabled()),
  )
  protected deleteMessage = computed(() =>
    this.text().deleteDialogMessage(this.deleting()?.name ?? '', this.lastFactor()),
  )

  constructor() {
    this.load()
    effect(() => {
      if (this.state.formOwner() === 'app') {
        untracked(() => {
          this.cancelAddQuietly()
          this.closeDelete()
        })
      }
    })
    inject(DestroyRef).onDestroy(() => {
      this.ceremony.abandon()
      this.password.set('')
      this.deletePassword.set('')
    })
  }

  protected load(): void {
    this.view.set('loading')
    const config = this.auth ? this.auth.authConfig().pipe(catchError(() => of(null))) : of(null)
    forkJoin([this.mfa.status(), config]).subscribe({
      next: ([status, config]) => {
        this.state.statusLoaded(status)
        this.passkeys.set(status.passkeys)
        this.totpEnabled.set(status.totpEnabled)
        this.serverAvailable.set(config ? config.passkeysAvailable === true : null)
        this.view.set('ready')
      },
      error: () => this.view.set('failed'),
    })
  }

  protected openAdd(): void {
    if (this.blockedReason() || this.appBusy()) {
      return
    }
    this.state.claimForm('passkeys')
    this.closeDelete()
    this.resetAdd()
    this.result.set(null)
    this.adding.set(true)
    this.focus(`#${this.id}-name`)
  }

  protected cancelAdd(): void {
    this.resetAdd()
    this.adding.set(false)
    this.focus('[data-opener="add"] button')
  }

  protected setName(value: string): void {
    this.name.set(value)
    this.nameError.set(null)
    this.clearNotice()
  }

  protected setPassword(value: string): void {
    this.password.set(value)
    this.passwordError.set(null)
    this.clearNotice()
  }

  protected submitAdd(): void {
    if (this.busy()) {
      return
    }
    const text = this.text()
    const name = this.name().trim() || text.defaultPasskeyName
    const nameProblem = passkeyNameProblem(name)
    if (nameProblem) {
      this.nameError.set(
        nameProblem === 'too-long'
          ? text.nameTooLong(PASSKEY_NAME_MAX)
          : text.nameControlCharacters,
      )
      this.focus(`#${this.id}-name`)
      return
    }
    if (this.password() === '') {
      this.passwordError.set(text.enterPassword)
      this.focus(`#${this.id}-password`)
      return
    }
    this.clearNotice()
    this.busy.set(true)
    this.ceremony
      .run({
        start: this.mfa.startPasskeyRegistration(this.password()),
        prompt: (publicKey) => {
          this.promptOpen.set(true)
          return createPasskeyCredential(publicKey)
        },
        finish: (challengeId, credential) =>
          this.mfa.finishPasskeyRegistration(challengeId, credential, name),
      })
      .subscribe({
        next: ({ result: passkey, abandoned }) => {
          this.state.passkeyAdded()
          if (!abandoned) {
            this.added(passkey)
          }
        },
        error: (err: unknown) => this.addFailed(err),
      })
  }

  private added(passkey: Passkey): void {
    this.cancelAddQuietly()
    this.passkeys.update((list) => [...list, passkey])
    this.result.set(this.text().passkeyAdded(passkey.name))
    this.focus(`[data-passkey-id="${CSS.escape(passkey.id)}"]`)
  }

  private addFailed(err: unknown): void {
    this.busy.set(false)
    this.promptOpen.set(false)
    if (classifyPasswordFailure(err) === 'wrong-password') {
      this.passwordError.set(this.text().wrongPassword)
      this.focus(`#${this.id}-password`)
      return
    }
    this.noticeVariant.set(classifyPasskeyError(err) === 'cancelled' ? 'info' : 'error')
    this.notice.set(addFailureMessage(err, this.text()))
    this.focus('.gbt-passkey-settings__submit button')
  }

  private clearNotice(): void {
    this.notice.set('')
    this.noticeVariant.set('error')
  }

  private resetAdd(): void {
    this.ceremony.abandon()
    this.name.set('')
    this.nameError.set(null)
    this.password.set('')
    this.passwordError.set(null)
    this.clearNotice()
    this.busy.set(false)
    this.promptOpen.set(false)
  }

  protected openDelete(passkey: Passkey): void {
    this.state.claimForm('passkeys')
    if (this.adding()) {
      this.cancelAddQuietly()
    }
    this.resetDelete()
    this.result.set(null)
    this.deleting.set(passkey)
    this.focus(`#${this.id}-delete-password`)
  }

  protected cancelDelete(): void {
    const target = this.deleting()
    this.closeDelete()
    if (target) {
      this.focus(`[data-passkey-id="${CSS.escape(target.id)}"] [data-opener="delete"] button`)
    }
  }

  protected setDeletePassword(value: string): void {
    this.deletePrompt.setPassword(value)
  }

  protected submitDelete(): void {
    if (this.deleteBusy() || !this.deleting()) {
      return
    }
    if (this.deletePassword() === '') {
      this.deletePasswordError.set(this.text().enterPassword)
      this.focus(`#${this.id}-delete-password`)
      return
    }
    this.deletePrompt.clearMessages()
    this.confirmingDelete.set(true)
  }

  protected closeDeleteDialog(): void {
    if (!this.deleteBusy()) {
      this.confirmingDelete.set(false)
      this.focus(`#${this.id}-delete-password`)
    }
  }

  protected delete(): void {
    const target = this.deleting()
    if (this.deleteBusy() || !target) {
      return
    }
    this.deleteBusy.set(true)
    this.mfa.deletePasskey(target.id, this.deletePassword()).subscribe({
      next: () => {
        this.state.passkeyGone()
        this.deleteBusy.set(false)
        this.confirmingDelete.set(false)
        this.closeDelete()
        this.passkeys.update((list) => list.filter((passkey) => passkey.id !== target.id))
        this.result.set(null)
        this.view.set('revoked')
        this.focus('[data-passkeys-anchor]')
        this.sessionRevoked.emit()
      },
      error: (err: unknown) => this.deleteFailed(err, target),
    })
  }

  private deleteFailed(err: unknown, target: Passkey): void {
    this.deleteBusy.set(false)
    this.confirmingDelete.set(false)
    if (isAuthPortError(err) && err.status === 404) {
      this.closeDelete()
      this.passkeys.update((list) => list.filter((passkey) => passkey.id !== target.id))
      this.state.passkeyGone()
      this.result.set(this.text().passkeyGone(target.name))
      this.focus('[data-passkeys-anchor]')
      return
    }
    const { wrongPassword, tooManyAttempts, deleteFailed: failed } = this.text()
    this.deletePrompt.failed(err, { wrongPassword, tooManyAttempts, failed })
    this.focus(`#${this.id}-delete-password`)
  }

  private closeDelete(): void {
    this.resetDelete()
    this.deleting.set(null)
  }

  private resetDelete(): void {
    this.deletePrompt.reset()
    this.confirmingDelete.set(false)
  }

  private cancelAddQuietly(): void {
    this.resetAdd()
    this.adding.set(false)
  }

  private focus(selector: string): void {
    focusAfterRender(this.host, this.injector, selector)
  }
}
