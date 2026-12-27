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
import { Badge } from '@masmarino/gabarit/badge'
import { Button } from '@masmarino/gabarit/button'
import { Icon } from '@masmarino/gabarit/icon'
import { GbtInput } from '@masmarino/gabarit/input'
import { Skeleton } from '@masmarino/gabarit/skeleton'
import { Alert } from '@masmarino/gabarit/alert'
import { Card } from '@masmarino/gabarit/card'
import { ConfirmDangerModal } from '@masmarino/gabarit/confirm-danger-modal'
import {
  DEFAULT_MFA_SETTINGS_LABELS,
  type MfaSettingsLabels,
  authLabels,
  MFA_PORT,
  type MfaStatus,
  focusAfterRender,
  classifyMfaFailure,
  MfaSettingsState,
  PasswordPrompt,
  warnBeforeLeaving,
} from '@masmarino/gabarit/auth'
import { BackupCodes, TotpQr } from '@masmarino/gabarit/mfa-enrollment'
import { type Prompt, promptCopy, removalCopy } from './mfa-settings-copy'

type View = 'loading' | 'failed' | 'ready' | 'enrolling' | 'codes' | 'revoked'
type CodesOrigin = 'enrolled' | 'regenerated'

let nextId = 0

@Component({
  selector: 'gbt-mfa-settings',
  imports: [
    FormsModule,
    NgTemplateOutlet,
    Badge,
    Button,
    GbtInput,
    Icon,
    Skeleton,
    Alert,
    BackupCodes,
    TotpQr,
    ConfirmDangerModal,
    Card,
  ],
  templateUrl: './mfa-settings.html',
  styleUrl: './mfa-settings.scss',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class MfaSettings {
  private readonly mfa = inject(MFA_PORT)
  private readonly state = inject(MfaSettingsState)
  private readonly host = inject<ElementRef<HTMLElement>>(ElementRef)
  private readonly injector = inject(Injector)

  labels = input<Partial<MfaSettingsLabels>>({})
  lowCodesThreshold = input(3)
  sessionRevoked = output<void>()

  protected readonly text = authLabels('mfaSettings', DEFAULT_MFA_SETTINGS_LABELS, this.labels)
  protected readonly id = `gbt-mfa-settings-${nextId++}`
  protected view = signal<View>('loading')
  protected status = signal<MfaStatus>({
    totpEnabled: false,
    backupCodesRemaining: 0,
    passkeys: [],
  })
  protected prompt = signal<Prompt | null>(null)
  private readonly passwordPrompt = new PasswordPrompt()
  protected readonly password = this.passwordPrompt.password
  protected readonly passwordError = this.passwordPrompt.error
  protected readonly notice = this.passwordPrompt.notice
  protected secret = signal('')
  protected otpauthUrl = signal('')
  protected code = signal('')
  protected codeError = signal<string | null>(null)
  protected backupCodes = signal<string[]>([])
  protected codesOrigin = signal<CodesOrigin>('enrolled')
  protected acknowledged = signal(false)
  protected busy = signal(false)
  protected confirmingDisable = signal(false)

  protected hasPasskey = computed(
    () => (this.state.passkeyCount() ?? this.status().passkeys.length) > 0,
  )
  protected hasFactor = computed(() => this.status().totpEnabled || this.hasPasskey())
  protected removal = computed(() => removalCopy(this.text(), this.hasPasskey()))
  protected lowCodes = computed(
    () => this.status().backupCodesRemaining <= this.lowCodesThreshold(),
  )
  protected codesLeft = computed(() => this.text().codesLeft(this.status().backupCodesRemaining))
  protected promptCopy = computed(() =>
    promptCopy(this.prompt() ?? 'enroll', this.text(), this.removal()),
  )
  protected heading = computed(() => {
    switch (this.view()) {
      case 'enrolling':
        return this.text().enrollingHeading
      case 'codes':
        return this.text().codesHeading
      default:
        return this.text().heading
    }
  })
  protected help = computed(() =>
    this.view() === 'codes' ? this.text().codesHelp : this.text().help,
  )

  constructor() {
    this.load()
    effect(() => {
      if (this.state.formOwner() === 'passkeys') {
        untracked(() => {
          if (this.prompt() !== null) {
            this.closePrompt()
            this.confirmingDisable.set(false)
          }
        })
      }
    })
    effect(() =>
      this.state.setAppFlowActive(this.view() === 'enrolling' || this.view() === 'codes'),
    )
    warnBeforeLeaving(this.host, () => this.view() === 'codes' && !this.acknowledged())
    inject(DestroyRef).onDestroy(() => {
      this.state.setAppFlowActive(false)
      this.password.set('')
      this.code.set('')
      this.secret.set('')
      this.otpauthUrl.set('')
      this.backupCodes.set([])
    })
  }

  protected load(): void {
    this.view.set('loading')
    this.mfa.status().subscribe({
      next: (status) => {
        this.state.statusLoaded(status)
        this.status.set(status)
        this.view.set('ready')
      },
      error: () => this.view.set('failed'),
    })
  }

  protected openPrompt(prompt: Prompt): void {
    this.state.claimForm('app')
    this.passwordPrompt.reset()
    this.prompt.set(prompt)
    this.focus(`#${this.id}-password`)
  }

  protected cancelPrompt(): void {
    const prompt = this.prompt()
    this.closePrompt()
    if (prompt) {
      this.focus(`[data-opener="${prompt}"] button`)
    }
  }

  protected setPassword(value: string): void {
    this.passwordPrompt.setPassword(value)
  }

  protected submitPrompt(): void {
    const prompt = this.prompt()
    if (this.busy() || !prompt) {
      return
    }
    if (this.password() === '') {
      this.passwordError.set(this.text().enterPassword)
      this.focus(`#${this.id}-password`)
      return
    }
    this.passwordPrompt.clearMessages()
    switch (prompt) {
      case 'enroll':
        return this.enroll()
      case 'regenerate':
        return this.regenerate()
      case 'disable':
        this.confirmingDisable.set(true)
        return
    }
  }

  private enroll(): void {
    this.busy.set(true)
    this.mfa.enroll(this.password()).subscribe({
      next: ({ secret, otpauthUrl }) => {
        this.busy.set(false)
        this.closePrompt()
        this.secret.set(secret)
        this.otpauthUrl.set(otpauthUrl)
        this.view.set('enrolling')
        this.focus('[data-mfa-anchor]')
      },
      error: (err: unknown) => this.promptFailed(err),
    })
  }

  private regenerate(): void {
    this.busy.set(true)
    this.mfa.regenerate(this.password()).subscribe({
      next: ({ backupCodes }) => {
        this.busy.set(false)
        this.closePrompt()
        this.showCodes(backupCodes, 'regenerated')
      },
      error: (err: unknown) => this.promptFailed(err),
    })
  }

  protected disable(): void {
    if (this.busy()) {
      return
    }
    this.busy.set(true)
    this.mfa.disable(this.password()).subscribe({
      next: () => {
        this.busy.set(false)
        this.confirmingDisable.set(false)
        this.closePrompt()
        this.status.update((status) => ({ ...status, totpEnabled: false }))
        this.view.set('revoked')
        this.focus('[data-mfa-anchor]')
        this.sessionRevoked.emit()
      },
      error: (err: unknown) => {
        this.confirmingDisable.set(false)
        this.promptFailed(err)
      },
    })
  }

  protected closeDisableDialog(): void {
    if (!this.busy()) {
      this.confirmingDisable.set(false)
      this.focus(`#${this.id}-password`)
    }
  }

  private promptFailed(err: unknown): void {
    this.busy.set(false)
    const { wrongPassword, tooManyAttempts } = this.text()
    this.passwordPrompt.failed(err, {
      wrongPassword,
      tooManyAttempts,
      failed: this.promptCopy().failed,
    })
    this.focus(`#${this.id}-password`)
  }

  private closePrompt(): void {
    this.passwordPrompt.reset()
    this.prompt.set(null)
  }

  protected activate(): void {
    if (this.busy()) {
      return
    }
    const code = this.code().replace(/\s+/g, '')
    if (code === '') {
      this.codeError.set(this.text().enterCode)
      this.focus(`#${this.id}-code`)
      return
    }
    this.codeError.set(null)
    this.notice.set('')
    this.busy.set(true)
    this.mfa.confirm(code).subscribe({
      next: ({ backupCodes }) => {
        this.busy.set(false)
        this.state.totpConfirmed()
        this.secret.set('')
        this.otpauthUrl.set('')
        this.code.set('')
        this.showCodes(backupCodes, 'enrolled')
      },
      error: (err: unknown) => {
        this.busy.set(false)
        switch (classifyMfaFailure(err)) {
          case 'wrong-code':
            this.codeError.set(this.text().wrongCode)
            this.code.set('')
            break
          case 'rate-limited':
            this.notice.set(this.text().tooManyAttempts)
            break
          default:
            this.notice.set(this.text().activationFailed)
        }
        this.focus(`#${this.id}-code`)
      },
    })
  }

  protected setCode(value: string): void {
    this.code.set(value)
    this.codeError.set(null)
    this.notice.set('')
  }

  protected cancelEnrollment(): void {
    this.secret.set('')
    this.otpauthUrl.set('')
    this.code.set('')
    this.codeError.set(null)
    this.notice.set('')
    this.view.set('ready')
    this.focus('[data-opener="enroll"] button')
  }

  private showCodes(codes: string[], origin: CodesOrigin): void {
    this.backupCodes.set(codes)
    this.codesOrigin.set(origin)
    this.acknowledged.set(false)
    this.view.set('codes')
    this.focus('[data-mfa-anchor]')
  }

  protected finishCodes(): void {
    if (!this.acknowledged()) {
      return
    }
    this.status.update((status) => ({
      ...status,
      totpEnabled: status.totpEnabled || this.codesOrigin() === 'enrolled',
      backupCodesRemaining: this.backupCodes().length,
    }))
    this.backupCodes.set([])
    this.acknowledged.set(false)
    this.view.set('ready')
    this.focus('[data-mfa-anchor]')
  }

  private focus(selector: string): void {
    focusAfterRender(this.host, this.injector, selector)
  }
}
